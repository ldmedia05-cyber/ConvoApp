//! Extraction of the uploaded ZIP and discovery of the real project root.

use anyhow::{bail, Context, Result};
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

use crate::util::IGNORED_DIRS;

/// Extract a ZIP archive into `dest`. Operates on a copy; the original ZIP is
/// never modified. Guards against path traversal ("zip slip").
pub fn extract_zip(zip_path: &Path, dest: &Path) -> Result<()> {
    let file = File::open(zip_path)
        .with_context(|| format!("opening zip {}", zip_path.display()))?;
    let mut archive = zip::ZipArchive::new(file).context("reading zip archive")?;

    std::fs::create_dir_all(dest)?;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let Some(enclosed) = entry.enclosed_name() else {
            // Skip entries with unsafe names.
            continue;
        };
        let out_path = dest.join(&enclosed);

        if entry.is_dir() {
            std::fs::create_dir_all(&out_path)?;
            continue;
        }
        if let Some(parent) = out_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut out = File::create(&out_path)
            .with_context(|| format!("creating {}", out_path.display()))?;
        io::copy(&mut entry, &mut out)?;
    }
    Ok(())
}

/// Given an extracted tree (or any source directory), find the directory that
/// actually contains the project. Lovable/GitHub ZIPs usually wrap everything
/// in a single top-level folder like `my-repo-main/`.
pub fn find_project_root(extracted: &Path) -> Result<PathBuf> {
    // 1. If a package.json sits at the top level, use it directly.
    if extracted.join("package.json").is_file() {
        return Ok(extracted.to_path_buf());
    }

    // 2. Search for the shallowest package.json.
    let mut best: Option<(usize, PathBuf)> = None;
    for entry in walkdir::WalkDir::new(extracted)
        .max_depth(4)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_name() == "package.json" && entry.file_type().is_file() {
            let path = entry.path().parent().unwrap().to_path_buf();
            if path
                .components()
                .any(|c| IGNORED_DIRS.contains(&c.as_os_str().to_string_lossy().as_ref()))
            {
                continue;
            }
            let depth = entry.depth();
            match &best {
                Some((d, _)) if *d <= depth => {}
                _ => best = Some((depth, path)),
            }
        }
    }
    if let Some((_, path)) = best {
        return Ok(path);
    }

    // 3. No package.json: if there is a single top-level directory, descend.
    let entries: Vec<_> = std::fs::read_dir(extracted)?
        .filter_map(|e| e.ok())
        .filter(|e| !e.file_name().to_string_lossy().starts_with("__MACOSX"))
        .collect();
    let dirs: Vec<_> = entries
        .iter()
        .filter(|e| e.path().is_dir())
        .collect();
    if dirs.len() == 1 && entries.len() == 1 {
        return Ok(dirs[0].path());
    }

    // 4. Fall back to the extraction root (could be a pre-built static site).
    if extracted.join("index.html").is_file() {
        return Ok(extracted.to_path_buf());
    }

    bail!("Could not locate a project inside the upload (no package.json or index.html found).")
}
