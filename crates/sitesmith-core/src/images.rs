//! Image reference discovery, classification, localization and placeholder
//! generation -- the headline "never break the build" feature.

use anyhow::Result;
use once_cell::sync::Lazy;
use regex::Regex;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::model::{ConvertOptions, ImageRef, ImageStatus};
use crate::templates;
use crate::util::{self, IMAGE_EXTS};

/// Files we scan for image references.
const SCANNED_EXTS: &[&str] = &["tsx", "ts", "jsx", "js", "mjs", "cjs", "css", "scss", "html", "json"];

/// Matches any quoted string that ends with an image extension.
static QUOTED_IMG: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"["'`]([^"'`]+?\.(?:png|jpe?g|gif|svg|webp|avif|ico|bmp))(?:[?#][^"'`]*)?["'`]"#)
        .unwrap()
});

/// Matches CSS `url(...)` references.
static CSS_URL: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"url\(\s*['"]?([^'")]+)['"]?\s*\)"#).unwrap());

/// Matches the `src` of an `<img ...>` tag (JSX or HTML), even when the URL has
/// no file extension (common with Lovable/Unsplash/CDN images).
static IMG_SRC: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"<img\b[^>]*?\bsrc\s*=\s*\{?\s*["']([^"'{}]+)["']"#).unwrap()
});

#[derive(Debug, Clone)]
struct RawRef {
    reference: String,
    source_file: String, // relative to project root
}

/// Scan the project tree and return de-duplicated raw references.
fn scan_references(root: &Path) -> Vec<RawRef> {
    let mut found: Vec<RawRef> = Vec::new();
    let mut seen: std::collections::HashSet<(String, String)> = std::collections::HashSet::new();

    for entry in walkdir::WalkDir::new(root)
        .into_iter()
        .filter_entry(|e| !is_ignored(e.path()))
        .filter_map(|e| e.ok())
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let ext = entry
            .path()
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if !SCANNED_EXTS.contains(&ext.as_str()) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(entry.path()) else {
            continue;
        };
        let rel = entry
            .path()
            .strip_prefix(root)
            .unwrap_or(entry.path())
            .to_string_lossy()
            .replace('\\', "/");

        let mut push = |reference: &str| {
            let reference = reference.trim().to_string();
            if reference.is_empty() {
                return;
            }
            let key = (reference.clone(), rel.clone());
            if seen.insert(key) {
                found.push(RawRef {
                    reference,
                    source_file: rel.clone(),
                });
            }
        };

        for cap in QUOTED_IMG.captures_iter(&text) {
            push(&cap[1]);
        }
        for cap in CSS_URL.captures_iter(&text) {
            let r = &cap[1];
            if util::looks_like_image(r) {
                push(r);
            }
        }
        for cap in IMG_SRC.captures_iter(&text) {
            let r = &cap[1];
            // An <img> always references an image; include extension-less remote
            // URLs too. Skip data: URIs and template expressions.
            if !r.starts_with("data:") && !r.contains("${") {
                push(r);
            }
        }
    }
    found
}

fn is_ignored(path: &Path) -> bool {
    path.components().any(|c| {
        util::IGNORED_DIRS.contains(&c.as_os_str().to_string_lossy().as_ref())
    })
}

/// Top-level entry: scan, classify, localize, and write placeholders.
/// Returns the list of resolved image references for the report.
pub fn process_images(root: &Path, options: &ConvertOptions) -> Result<Vec<ImageRef>> {
    let raw = scan_references(root);
    let images_dir = root.join("public").join("images");
    std::fs::create_dir_all(&images_dir)?;

    // Group references by their resolved target filename so the report lists
    // each unique image once with every usage location.
    let mut by_ref: BTreeMap<String, ImageRef> = BTreeMap::new();

    for r in &raw {
        let is_remote = is_remote_url(&r.reference);
        let filename = util::safe_filename(&r.reference);
        let entry = by_ref.entry(r.reference.clone()).or_insert_with(|| ImageRef {
            reference: r.reference.clone(),
            filename: filename.clone(),
            used_in: Vec::new(),
            usage_hint: usage_hint(&filename, &r.source_file),
            is_remote,
            status: ImageStatus::Missing, // resolved below
        });
        if !entry.used_in.contains(&r.source_file) {
            entry.used_in.push(r.source_file.clone());
        }
    }

    let mut results = Vec::new();
    for (_, mut img) in by_ref {
        resolve_one(root, &images_dir, &mut img, options)?;
        results.push(img);
    }

    // Stable order: missing first (most actionable), then by filename.
    results.sort_by(|a, b| {
        let rank = |s: ImageStatus| match s {
            ImageStatus::Missing => 0,
            ImageStatus::Downloaded => 1,
            ImageStatus::Present => 2,
        };
        rank(a.status)
            .cmp(&rank(b.status))
            .then(a.filename.cmp(&b.filename))
    });
    Ok(results)
}

fn resolve_one(
    root: &Path,
    images_dir: &Path,
    img: &mut ImageRef,
    options: &ConvertOptions,
) -> Result<()> {
    if img.is_remote {
        if options.download_remote_images {
            if let Ok(bytes) = download(&img.reference, options.network_timeout_secs) {
                if !bytes.is_empty() {
                    util::write_bytes(&images_dir.join(&img.filename), &bytes)?;
                    img.status = ImageStatus::Downloaded;
                    return Ok(());
                }
            }
        }
        // Could not (or chose not to) download. The remote URL still works at
        // runtime if reachable, but we flag it as a missing *source* image and
        // drop a local placeholder under the normalized name.
        write_placeholder(&images_dir.join(&img.filename))?;
        img.status = ImageStatus::Missing;
        return Ok(());
    }

    // Local reference: try to find the file already present in the upload.
    if let Some(existing) = resolve_local(root, img) {
        // Copy into public/images so all assets are collected in one place.
        let dest = images_dir.join(&img.filename);
        if existing != dest {
            std::fs::copy(&existing, &dest).ok();
        }
        img.status = ImageStatus::Present;
        return Ok(());
    }

    // Missing: create a placeholder at BOTH the referenced location (so any
    // `import`/public path resolves) and in public/images for the gallery.
    if let Some(target) = referenced_target_path(root, img) {
        write_placeholder(&target)?;
    }
    write_placeholder(&images_dir.join(&img.filename))?;
    img.status = ImageStatus::Missing;
    Ok(())
}

/// Try to locate the referenced file inside the upload.
fn resolve_local(root: &Path, img: &ImageRef) -> Option<PathBuf> {
    // 1. Precise resolution against the referenced target path.
    if let Some(target) = referenced_target_path(root, img) {
        if target.is_file() {
            return Some(target);
        }
    }
    // 2. Fallback: any file with the same basename anywhere in the upload.
    let base = Path::new(&img.reference)
        .file_name()
        .and_then(|n| n.to_str())?;
    util::find_file(root, base)
}

/// Compute where, inside the output project, a reference is expected to live.
fn referenced_target_path(root: &Path, img: &ImageRef) -> Option<PathBuf> {
    let reference = img.reference.split(['?', '#']).next().unwrap_or(&img.reference);

    if let Some(rest) = reference.strip_prefix('/') {
        // Public absolute path -> public/<rest>
        return Some(root.join("public").join(rest));
    }
    if let Some(rest) = reference.strip_prefix("@/") {
        // Vite "@" alias -> src/
        return Some(root.join("src").join(rest));
    }
    if reference.starts_with("./") || reference.starts_with("../") {
        // Relative to the first file it is used in.
        let from = img.used_in.first()?;
        let from_dir = root.join(from).parent()?.to_path_buf();
        return normalize(&from_dir.join(reference));
    }
    if !reference.contains("://") {
        // Bare path like "assets/hero.png": resolve relative to the using file,
        // then fall back to src/.
        if let Some(from) = img.used_in.first() {
            if let Some(dir) = root.join(from).parent() {
                if let Some(p) = normalize(&dir.join(reference)) {
                    return Some(p);
                }
            }
        }
        return Some(root.join("src").join(reference));
    }
    None
}

/// Resolve `..`/`.` components without requiring the path to exist.
fn normalize(p: &Path) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for comp in p.components() {
        match comp {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    Some(out)
}

fn write_placeholder(path: &Path) -> Result<()> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("png")
        .to_ascii_lowercase();
    let label = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("image");

    let bytes = match ext.as_str() {
        "svg" => templates::placeholder_svg(label).into_bytes(),
        "jpg" | "jpeg" => raster_placeholder(true),
        _ => raster_placeholder(false), // png and everything else
    };
    util::write_bytes(path, &bytes)
}

/// Generate a light-gray raster placeholder so the site renders something
/// instead of a broken image. `jpeg` selects JPEG encoding, otherwise PNG.
fn raster_placeholder(jpeg: bool) -> Vec<u8> {
    use image::{ImageBuffer, Rgb};
    let (w, h) = (1200u32, 800u32);
    let img = ImageBuffer::from_fn(w, h, |x, y| {
        // Subtle checkerboard so it reads as a placeholder.
        let cell = ((x / 40) + (y / 40)) % 2;
        if cell == 0 {
            Rgb([226u8, 232u8, 240u8])
        } else {
            Rgb([203u8, 213u8, 225u8])
        }
    });
    let mut out = std::io::Cursor::new(Vec::new());
    let fmt = if jpeg {
        image::ImageFormat::Jpeg
    } else {
        image::ImageFormat::Png
    };
    // Encoding a solid-ish buffer cannot realistically fail; fall back to empty.
    if image::DynamicImage::ImageRgb8(img)
        .write_to(&mut out, fmt)
        .is_err()
    {
        return Vec::new();
    }
    out.into_inner()
}

fn is_remote_url(reference: &str) -> bool {
    reference.starts_with("http://")
        || reference.starts_with("https://")
        || reference.starts_with("//")
}

fn download(url: &str, timeout_secs: u64) -> Result<Vec<u8>> {
    let url = if let Some(rest) = url.strip_prefix("//") {
        format!("https://{rest}")
    } else {
        url.to_string()
    };
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(timeout_secs))
        .build();
    let resp = agent.get(&url).call()?;
    let mut bytes: Vec<u8> = Vec::new();
    use std::io::Read;
    resp.into_reader()
        .take(25 * 1024 * 1024)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// A friendly guess of where an image is used, based on its name and location.
fn usage_hint(filename: &str, source_file: &str) -> String {
    let stem = filename.rsplit('.').nth(1).unwrap_or(filename).to_lowercase();
    let keywords = [
        ("hero", "hero / banner section"),
        ("logo", "site logo"),
        ("banner", "banner section"),
        ("avatar", "avatar / profile image"),
        ("team", "team section"),
        ("menu", "menu item"),
        ("product", "product card"),
        ("gallery", "gallery"),
        ("about", "about section"),
        ("bg", "background"),
        ("background", "background"),
        ("icon", "icon"),
        ("feature", "features section"),
        ("testimonial", "testimonials section"),
    ];
    for (k, label) in keywords {
        if stem.contains(k) {
            return format!("{label} (in {source_file})");
        }
    }
    format!("used in {source_file}")
}

/// Whether a filename has a recognized image extension.
pub fn has_image_ext(name: &str) -> bool {
    Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| IMAGE_EXTS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// Write the default `placeholder.png` used by generated content files.
pub fn write_default_placeholder(path: &Path) -> Result<()> {
    write_placeholder(path)
}
