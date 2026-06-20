//! End-to-end conversion test against a realistic Lovable-style export.

use sitesmith_core::convert::convert;
use sitesmith_core::model::{ConvertOptions, Framework};
use std::path::{Path, PathBuf};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lovable-export")
}

fn deterministic_options() -> ConvertOptions {
    ConvertOptions {
        // Keep the test offline & deterministic: don't hit the network.
        download_remote_images: false,
        verify_build: false,
        network_timeout_secs: 1,
    }
}

#[test]
fn converts_lovable_export_end_to_end() {
    let tmp = tempfile::tempdir().unwrap();
    let out = tmp.path().join("converted");

    let mut progress = |_u| {};
    let report = convert(&fixture(), &out, &deterministic_options(), &mut progress)
        .expect("conversion should succeed");

    // --- framework detection ---
    assert_eq!(report.framework, Framework::ViteReact);

    // --- core scaffold files exist ---
    for f in [
        "index.html",
        "src/main.tsx",
        "src/App.tsx",
        "src/index.css",
        "vite.config.ts",
        "package.json",
        "vercel.json",
        ".gitignore",
        ".env.example",
        "DEPLOY.md",
        "MISSING_IMAGES.md",
        "src/data/content.js",
        "src/data/products.js",
        "public/images/placeholder.png",
    ] {
        assert!(out.join(f).is_file(), "expected output file: {f}");
    }

    // --- the original App was preserved (visually faithful) ---
    let app = std::fs::read_to_string(out.join("src/App.tsx")).unwrap();
    assert!(app.contains("Freshly pulled"), "original App content kept");

    // --- present image copied into public/images ---
    assert!(out.join("public/images/hero-espresso.jpg").is_file());

    // --- missing images get placeholders so the build never breaks ---
    assert!(out.join("public/images/menu-cortado.jpg").is_file());
    assert!(out.join("public/images/menu-mocha.png").is_file());
    assert!(out.join("public/images/pattern.svg").is_file());

    // --- classification counts ---
    assert_eq!(report.present_count(), 1, "only hero-espresso is present");
    assert_eq!(
        report.missing_count(),
        4,
        "cortado, mocha, pattern.svg and the remote unsplash image are missing"
    );

    // --- Lovable prompt is generated and mentions the right files ---
    assert!(report.lovable_prompt.contains("public/images/"));
    assert!(report.lovable_prompt.contains("menu-cortado.jpg"));
    assert!(report.lovable_prompt.contains("menu-mocha.png"));

    // MISSING_IMAGES.md mirrors the prompt.
    let md = std::fs::read_to_string(out.join("MISSING_IMAGES.md")).unwrap();
    assert!(md.contains("menu-cortado.jpg"));
    assert!(md.contains("Copy-paste prompt for Lovable"));

    // --- package.json normalized to a plain `vite build` ---
    let pkg: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(out.join("package.json")).unwrap()).unwrap();
    assert_eq!(pkg["scripts"]["build"], "vite build");
    assert_eq!(pkg["type"], "module");

    // --- no secrets leaked anywhere in the output ---
    assert!(!output_contains_secret(&out), "no secret-looking values in output");

    // --- the original fixture was NOT modified ---
    assert!(!fixture().join("src/data/content.js").exists());
    assert!(!fixture().join("public/images").exists());
}

#[test]
fn packs_output_into_zip() {
    let tmp = tempfile::tempdir().unwrap();
    let out = tmp.path().join("converted");
    let zip = tmp.path().join("site.zip");

    let mut progress = |_u| {};
    convert(&fixture(), &out, &deterministic_options(), &mut progress).unwrap();
    sitesmith_core::pack::zip_dir(&out, &zip).unwrap();

    assert!(zip.is_file());
    assert!(std::fs::metadata(&zip).unwrap().len() > 0);
}

/// Crude scan for obviously-sensitive values that must never appear.
fn output_contains_secret(dir: &Path) -> bool {
    let needles = ["BEGIN PRIVATE KEY", "service_role", "sk_live_", "AKIA"];
    for entry in walkdir_lite(dir) {
        if let Ok(text) = std::fs::read_to_string(&entry) {
            if needles.iter().any(|n| text.contains(n)) {
                return true;
            }
        }
    }
    false
}

fn walkdir_lite(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                out.extend(walkdir_lite(&p));
            } else {
                out.push(p);
            }
        }
    }
    out
}
