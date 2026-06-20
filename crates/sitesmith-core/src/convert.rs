//! The conversion orchestrator: ties together extraction, analysis, scaffolding,
//! content externalization, image processing, deploy prep and verification.

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

use crate::model::{
    ConvertOptions, ConvertReport, GeneratedFile, Phase, ProgressUpdate, VerifyResult,
};
use crate::util;
use crate::{analyze, content, extract, images, prompt, scaffold, verify};

/// No-op progress sink.
pub fn no_progress(_: ProgressUpdate) {}

/// Convert an uploaded ZIP (or an already-extracted directory) into a clean,
/// static Vite + React + Tailwind project written to `output_dir`.
///
/// The original input is never modified; everything happens on a copy.
pub fn convert(
    input: &Path,
    output_dir: &Path,
    options: &ConvertOptions,
    progress: &mut dyn FnMut(ProgressUpdate),
) -> Result<ConvertReport> {
    let mut emit = |phase: Phase, msg: &str, frac: f32| {
        progress(ProgressUpdate {
            phase,
            message: msg.to_string(),
            fraction: frac,
        });
    };

    emit(Phase::Analyze, "Reading the upload", 0.05);

    // --- Resolve & extract the source onto a temp working copy. ---
    let mut warnings: Vec<String> = Vec::new();
    let temp = make_temp_dir()?;
    let extracted: PathBuf = if input.is_dir() {
        input.to_path_buf()
    } else {
        extract::extract_zip(input, &temp)
            .with_context(|| "Failed to read the ZIP. Is it a valid GitHub export?")?;
        temp.clone()
    };

    let source_root = extract::find_project_root(&extracted)?;

    // --- Prepare a clean output directory and copy the source into it. ---
    prepare_output_dir(output_dir)?;
    util::copy_dir_filtered(&source_root, output_dir)
        .context("copying source project into the output folder")?;

    // --- Analyze. ---
    let analysis = analyze::analyze(output_dir)?;
    emit(Phase::Analyze, &analysis.summary, 0.15);
    if matches!(
        analysis.framework,
        crate::model::Framework::Next
            | crate::model::Framework::TanStackStart
            | crate::model::Framework::Remix
    ) {
        warnings.push(format!(
            "Source looks like {}. SiteSmith produced a best-effort static Vite build; review the result and re-wire any server-only features.",
            analysis.framework.label()
        ));
    }

    // --- Scan & localize images BEFORE generating content so generated files
    //     only ever reference assets we know exist. ---
    emit(Phase::ScanImages, "Scanning for image references", 0.30);
    let image_refs = images::process_images(output_dir, options)?;

    // --- Scaffold config + entry files. ---
    emit(Phase::Convert, "Building the static Vite + React project", 0.50);
    let mut changes = scaffold::scaffold_project(output_dir, &analysis)?;

    // --- Externalize editable content. ---
    emit(Phase::Externalize, "Externalizing editable content", 0.65);
    let generated: Vec<GeneratedFile> = content::externalize(output_dir, &analysis, &image_refs)?;
    changes.push("Externalized editable content into src/data/".to_string());

    // --- Deploy prep. ---
    emit(Phase::DeployPrep, "Adding deploy files", 0.75);
    let site_name = analysis
        .title
        .clone()
        .or_else(|| analysis.package_name.clone())
        .unwrap_or_else(|| "My Site".to_string());
    changes.extend(scaffold::write_deploy_files(output_dir, &site_name)?);

    // --- Missing-image prompt + report doc. ---
    let lovable_prompt = prompt::lovable_prompt(&image_refs);
    let missing_md = prompt::missing_images_md(&image_refs, &lovable_prompt);
    util::write_file(&output_dir.join("MISSING_IMAGES.md"), &missing_md)?;

    let missing = image_refs
        .iter()
        .filter(|i| matches!(i.status, crate::model::ImageStatus::Missing))
        .count();
    if missing > 0 {
        changes.push(format!(
            "Flagged {missing} missing image{} and generated a Lovable prompt (see MISSING_IMAGES.md)",
            if missing == 1 { "" } else { "s" }
        ));
    }

    // --- Optional verification. ---
    let verify = if options.verify_build {
        emit(Phase::Verify, "Running npm install && npm run build", 0.85);
        verify::verify_build(output_dir)
    } else {
        VerifyResult {
            ran: false,
            success: false,
            message: "Build verification was skipped.".to_string(),
        }
    };

    // --- Clean up the temp extraction copy. ---
    if extracted == temp {
        std::fs::remove_dir_all(&temp).ok();
    }

    emit(Phase::Done, "Conversion complete", 1.0);

    Ok(ConvertReport {
        output_dir: output_dir.to_path_buf(),
        framework: analysis.framework,
        source_summary: analysis.summary,
        steps: vec![
            Phase::Analyze.label().to_string(),
            Phase::Convert.label().to_string(),
            Phase::Externalize.label().to_string(),
            Phase::ScanImages.label().to_string(),
            Phase::DeployPrep.label().to_string(),
            if options.verify_build {
                Phase::Verify.label().to_string()
            } else {
                "Verify build (skipped)".to_string()
            },
        ],
        changes,
        generated_files: generated,
        images: image_refs,
        lovable_prompt,
        warnings,
        verify,
    })
}

fn prepare_output_dir(output_dir: &Path) -> Result<()> {
    if output_dir.exists() {
        std::fs::remove_dir_all(output_dir)
            .with_context(|| format!("clearing output dir {}", output_dir.display()))?;
    }
    std::fs::create_dir_all(output_dir)?;
    Ok(())
}

fn make_temp_dir() -> Result<PathBuf> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("sitesmith-extract-{nanos}"));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}
