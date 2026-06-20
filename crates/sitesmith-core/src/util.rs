//! Small filesystem and string helpers.

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// Directories we never copy from the source project.
pub const IGNORED_DIRS: &[&str] = &[
    "node_modules",
    ".git",
    ".github",
    "dist",
    "build",
    ".next",
    ".turbo",
    ".cache",
    ".vercel",
    ".netlify",
    "out",
    ".vscode",
    ".idea",
];

/// Recursively copy `from` into `to`, skipping ignored directories.
pub fn copy_dir_filtered(from: &Path, to: &Path) -> Result<()> {
    for entry in walkdir::WalkDir::new(from)
        .into_iter()
        .filter_entry(|e| !is_ignored(e.path(), from))
    {
        let entry = entry?;
        let rel = entry.path().strip_prefix(from).unwrap();
        if rel.as_os_str().is_empty() {
            continue;
        }
        let dest = to.join(rel);
        if entry.file_type().is_dir() {
            std::fs::create_dir_all(&dest)
                .with_context(|| format!("creating dir {}", dest.display()))?;
        } else if entry.file_type().is_file() {
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent).ok();
            }
            std::fs::copy(entry.path(), &dest)
                .with_context(|| format!("copying {}", entry.path().display()))?;
        }
    }
    Ok(())
}

fn is_ignored(path: &Path, root: &Path) -> bool {
    if path == root {
        return false;
    }
    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
        if path.is_dir() && IGNORED_DIRS.contains(&name) {
            return true;
        }
    }
    false
}

/// Write a file, creating parent directories as needed.
pub fn write_file(path: &Path, contents: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("creating dir {}", parent.display()))?;
    }
    std::fs::write(path, contents).with_context(|| format!("writing {}", path.display()))?;
    Ok(())
}

/// Write bytes, creating parent directories as needed.
pub fn write_bytes(path: &Path, contents: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("creating dir {}", parent.display()))?;
    }
    std::fs::write(path, contents).with_context(|| format!("writing {}", path.display()))?;
    Ok(())
}

/// Sanitize an arbitrary reference into a safe, lowercase filename.
pub fn safe_filename(reference: &str) -> String {
    // Strip query strings / fragments and take the last path segment.
    let no_query = reference.split(['?', '#']).next().unwrap_or(reference);
    let base = no_query
        .trim_end_matches('/')
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(no_query);

    let mut cleaned: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();

    // Collapse repeated dashes.
    while cleaned.contains("--") {
        cleaned = cleaned.replace("--", "-");
    }
    cleaned = cleaned.trim_matches('-').to_string();

    if cleaned.is_empty() || !cleaned.contains('.') {
        // Derive an extension if we can, default to .png.
        let ext = extension_of(reference).unwrap_or_else(|| "png".to_string());
        let stem = if cleaned.is_empty() {
            "image".to_string()
        } else {
            cleaned
        };
        return format!("{stem}.{ext}");
    }
    cleaned
}

/// Extract a lowercase image extension from a reference, if present.
pub fn extension_of(reference: &str) -> Option<String> {
    let no_query = reference.split(['?', '#']).next().unwrap_or(reference);
    let ext = Path::new(no_query)
        .extension()
        .and_then(|e| e.to_str())?
        .to_ascii_lowercase();
    if IMAGE_EXTS.contains(&ext.as_str()) {
        Some(ext)
    } else {
        None
    }
}

/// All image extensions we recognize.
pub const IMAGE_EXTS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "svg", "webp", "avif", "ico", "bmp",
];

/// Whether a path looks like an image based on extension.
pub fn looks_like_image(reference: &str) -> bool {
    extension_of(reference).is_some()
}

/// Find the first file matching `name` anywhere under `root`.
pub fn find_file(root: &Path, name: &str) -> Option<PathBuf> {
    walkdir::WalkDir::new(root)
        .into_iter()
        .filter_map(|e| e.ok())
        .find(|e| {
            e.file_type().is_file()
                && e.path().file_name().and_then(|n| n.to_str()) == Some(name)
                && !IGNORED_DIRS
                    .iter()
                    .any(|d| e.path().components().any(|c| c.as_os_str() == *d))
        })
        .map(|e| e.path().to_path_buf())
}
