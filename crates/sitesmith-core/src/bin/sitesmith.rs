//! Headless CLI for the SiteSmith conversion engine.
//!
//! Usage:
//!   sitesmith convert <input.zip|dir> --out <dir> [--verify] [--no-download]
//!                                     [--json] [--zip <output.zip>]
//!
//! Examples:
//!   sitesmith convert ./export.zip --out ./converted
//!   sitesmith convert ./export.zip --out ./converted --verify --zip ./site.zip

use std::path::PathBuf;
use std::process::ExitCode;

use sitesmith_core::convert::convert;
use sitesmith_core::model::{ConvertOptions, ImageStatus, ProgressUpdate};
use sitesmith_core::pack;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> anyhow::Result<ExitCode> {
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        print_help();
        return Ok(ExitCode::SUCCESS);
    }
    if args[0] != "convert" {
        eprintln!("unknown command: {}", args[0]);
        print_help();
        return Ok(ExitCode::FAILURE);
    }

    let mut input: Option<PathBuf> = None;
    let mut out: Option<PathBuf> = None;
    let mut zip_out: Option<PathBuf> = None;
    let mut json = false;
    let mut options = ConvertOptions::default();

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--out" | "-o" => {
                i += 1;
                out = args.get(i).map(PathBuf::from);
            }
            "--zip" => {
                i += 1;
                zip_out = args.get(i).map(PathBuf::from);
            }
            "--verify" => options.verify_build = true,
            "--no-download" => options.download_remote_images = false,
            "--json" => json = true,
            other if !other.starts_with('-') && input.is_none() => {
                input = Some(PathBuf::from(other));
            }
            other => {
                anyhow::bail!("unexpected argument: {other}");
            }
        }
        i += 1;
    }

    let input = input.ok_or_else(|| anyhow::anyhow!("missing <input.zip|dir>"))?;
    let out = out.ok_or_else(|| anyhow::anyhow!("missing --out <dir>"))?;

    let mut progress = |u: ProgressUpdate| {
        if !json {
            eprintln!("[{:>3.0}%] {}", u.fraction * 100.0, u.message);
        }
    };

    let report = convert(&input, &out, &options, &mut progress)?;

    if let Some(zip_path) = &zip_out {
        pack::zip_dir(&out, zip_path)?;
    }

    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        print_human(&report, zip_out.as_deref());
    }

    // Exit non-zero only if a requested verification failed.
    if report.verify.ran && !report.verify.success {
        return Ok(ExitCode::FAILURE);
    }
    Ok(ExitCode::SUCCESS)
}

fn print_human(report: &sitesmith_core::ConvertReport, zip_out: Option<&std::path::Path>) {
    println!("\n=== SiteSmith conversion complete ===");
    println!("Framework : {}", report.framework.label());
    println!("Output    : {}", report.output_dir.display());
    if let Some(z) = zip_out {
        println!("ZIP       : {}", z.display());
    }

    println!("\nChanges:");
    for c in &report.changes {
        println!("  - {c}");
    }

    println!(
        "\nImages: {} found/localized, {} missing (placeholders generated).",
        report.present_count(),
        report.missing_count()
    );
    for img in &report.images {
        let tag = match img.status {
            ImageStatus::Present => "present",
            ImageStatus::Downloaded => "downloaded",
            ImageStatus::Missing => "MISSING",
        };
        println!("  [{tag:>10}] {}  ({})", img.filename, img.usage_hint);
    }

    if !report.lovable_prompt.is_empty() {
        println!("\n--- Paste this into Lovable ---");
        println!("{}", report.lovable_prompt);
        println!("-------------------------------");
    }

    if !report.warnings.is_empty() {
        println!("\nWarnings:");
        for w in &report.warnings {
            println!("  ! {w}");
        }
    }

    if report.verify.ran {
        println!(
            "\nVerify: {}\n{}",
            if report.verify.success { "PASSED" } else { "FAILED" },
            report.verify.message
        );
    }
}

fn print_help() {
    println!(
        r#"SiteSmith - convert Lovable/GitHub export ZIPs into static Vite + React + Tailwind sites.

USAGE:
  sitesmith convert <input.zip|dir> --out <dir> [options]

OPTIONS:
  -o, --out <dir>     Output directory for the converted project (required)
      --zip <path>    Also write the converted project to a ZIP at <path>
      --verify        Run `npm install && npm run build` to verify the output
      --no-download   Do not attempt to download remote image references
      --json          Print the conversion report as JSON
  -h, --help          Show this help
"#
    );
}
