//! Scaffolding: ensure the output is a clean, buildable Vite + React + Tailwind
//! project. Existing good files are preserved; only what's missing is created.

use anyhow::Result;
use serde_json::{json, Map, Value};
use std::path::Path;

use crate::analyze::Analysis;
use crate::model::Framework;
use crate::templates;
use crate::util;

/// Pinned, widely-cached toolchain versions for generated projects.
const REQUIRED_DEPS: &[(&str, &str)] = &[("react", "^18.3.1"), ("react-dom", "^18.3.1")];
const REQUIRED_DEV_DEPS: &[(&str, &str)] = &[
    ("@vitejs/plugin-react", "^4.3.4"),
    ("vite", "^5.4.10"),
    ("tailwindcss", "^3.4.14"),
    ("postcss", "^8.4.47"),
    ("autoprefixer", "^10.4.20"),
    ("typescript", "^5.6.3"),
    ("@types/react", "^18.3.12"),
    ("@types/react-dom", "^18.3.1"),
];
/// Framework deps that don't belong in a plain Vite SPA.
const STRIP_DEPS: &[&str] = &[
    "next",
    "react-scripts",
    "@remix-run/react",
    "@remix-run/node",
    "@remix-run/serve",
    "@tanstack/start",
    "@tanstack/react-start",
];

fn first_existing(root: &Path, names: &[&str]) -> Option<String> {
    names
        .iter()
        .find(|n| root.join(n).is_file())
        .map(|n| n.to_string())
}

/// Ensure all config + entry files exist. Returns a list of changes for the report.
pub fn scaffold_project(root: &Path, analysis: &Analysis) -> Result<Vec<String>> {
    let mut changes = Vec::new();
    let title = analysis
        .title
        .clone()
        .or_else(|| analysis.package_name.clone())
        .unwrap_or_else(|| "My Site".to_string());

    // --- entry HTML ---
    let index = root.join("index.html");
    if !index.is_file() {
        util::write_file(&index, &templates::index_html(&title))?;
        changes.push("Added index.html entry point".to_string());
    } else {
        ensure_index_html_entry(&index, &mut changes)?;
    }

    // --- main entry ---
    if first_existing(root, &["src/main.tsx", "src/main.jsx", "src/main.ts", "src/index.tsx", "src/index.jsx"]).is_none() {
        util::write_file(&root.join("src/main.tsx"), templates::MAIN_TSX)?;
        changes.push("Added src/main.tsx React entry point".to_string());
    }

    // --- App component ---
    if first_existing(root, &["src/App.tsx", "src/App.jsx", "src/app.tsx"]).is_none() {
        util::write_file(&root.join("src/App.tsx"), templates::FALLBACK_APP_TSX)?;
        changes.push(
            "Generated a faithful src/App.tsx that renders your externalized content".to_string(),
        );
    }

    // --- global stylesheet w/ Tailwind directives ---
    ensure_index_css(root, &mut changes)?;

    // --- config files (create only if missing) ---
    create_if_missing(root, "vite.config.ts", templates::VITE_CONFIG_TS, &["vite.config.js", "vite.config.mjs"], &mut changes)?;
    create_if_missing(root, "tailwind.config.js", templates::TAILWIND_CONFIG_JS, &["tailwind.config.ts", "tailwind.config.cjs"], &mut changes)?;
    create_if_missing(root, "postcss.config.js", templates::POSTCSS_CONFIG_JS, &["postcss.config.cjs", "postcss.config.mjs", "postcss.config.ts"], &mut changes)?;
    create_if_missing(root, "tsconfig.json", templates::TSCONFIG_JSON, &[], &mut changes)?;
    create_if_missing(root, "tsconfig.node.json", templates::TSCONFIG_NODE_JSON, &[], &mut changes)?;

    // --- favicon + guaranteed placeholder image ---
    let favicon = root.join("public/favicon.svg");
    if !favicon.is_file() {
        util::write_file(&favicon, templates::FAVICON_SVG)?;
    }
    ensure_placeholder_image(root)?;

    // --- normalize package.json ---
    normalize_package_json(root, analysis, &title, &mut changes)?;

    if analysis.framework == Framework::Next
        || analysis.framework == Framework::TanStackStart
        || analysis.framework == Framework::Remix
    {
        changes.push(format!(
            "Replaced {} SSR scaffolding with a static Vite + React setup",
            analysis.framework.label()
        ));
    }

    Ok(changes)
}

fn create_if_missing(
    root: &Path,
    primary: &str,
    contents: &str,
    alternates: &[&str],
    changes: &mut Vec<String>,
) -> Result<()> {
    if root.join(primary).is_file() {
        return Ok(());
    }
    if alternates.iter().any(|a| root.join(a).is_file()) {
        return Ok(());
    }
    util::write_file(&root.join(primary), contents)?;
    changes.push(format!("Added {primary}"));
    Ok(())
}

fn ensure_index_html_entry(index: &Path, changes: &mut Vec<String>) -> Result<()> {
    let html = std::fs::read_to_string(index)?;
    if html.contains("/src/main.tsx")
        || html.contains("/src/main.jsx")
        || html.contains("/src/index.tsx")
    {
        return Ok(());
    }
    // index.html exists but doesn't load a module entry (e.g. a built file).
    // Rewrite it to the clean template so Vite can serve it.
    let title = extract_title(&html).unwrap_or_else(|| "My Site".to_string());
    util::write_file(index, &templates::index_html(&title))?;
    changes.push("Rewrote index.html to load the Vite React entry".to_string());
    Ok(())
}

fn extract_title(html: &str) -> Option<String> {
    let lower = html.to_lowercase();
    let start = lower.find("<title>")? + "<title>".len();
    let end = lower[start..].find("</title>")? + start;
    Some(html[start..end].trim().to_string()).filter(|s| !s.is_empty())
}

fn ensure_index_css(root: &Path, changes: &mut Vec<String>) -> Result<()> {
    let candidates = ["src/index.css", "src/main.css", "src/globals.css", "src/app.css"];
    if let Some(found) = candidates.iter().find(|c| root.join(c).is_file()) {
        let path = root.join(found);
        let css = std::fs::read_to_string(&path)?;
        if !css.contains("@tailwind") {
            let merged = format!("{}\n{}", "@tailwind base;\n@tailwind components;\n@tailwind utilities;\n", css);
            util::write_file(&path, &merged)?;
            changes.push(format!("Added Tailwind directives to {found}"));
        }
        return Ok(());
    }
    util::write_file(&root.join("src/index.css"), templates::INDEX_CSS)?;
    changes.push("Added src/index.css with Tailwind directives".to_string());
    Ok(())
}

fn ensure_placeholder_image(root: &Path) -> Result<()> {
    let path = root.join("public/images/placeholder.png");
    if !path.is_file() {
        crate::images::write_default_placeholder(&path)?;
    }
    Ok(())
}

fn normalize_package_json(
    root: &Path,
    analysis: &Analysis,
    title: &str,
    changes: &mut Vec<String>,
) -> Result<()> {
    let path = root.join("package.json");
    let mut pkg: Map<String, Value> = if path.is_file() {
        serde_json::from_str(&std::fs::read_to_string(&path)?).unwrap_or_default()
    } else {
        Map::new()
    };

    if !pkg.contains_key("name") {
        let slug = title
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect::<String>();
        let slug = slug.trim_matches('-').to_string();
        pkg.insert("name".into(), json!(if slug.is_empty() { "sitesmith-site".into() } else { slug }));
    }
    pkg.entry("private").or_insert(json!(true));
    pkg.insert("type".into(), json!("module"));
    pkg.entry("version").or_insert(json!("0.0.0"));

    // Scripts: a plain Vite build (esbuild) so the build never fails on type errors.
    let scripts = pkg
        .entry("scripts")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .unwrap();
    scripts.insert("dev".into(), json!("vite"));
    scripts.insert("build".into(), json!("vite build"));
    scripts.insert("preview".into(), json!("vite preview"));

    merge_deps(&mut pkg, "dependencies", REQUIRED_DEPS);
    merge_deps(&mut pkg, "devDependencies", REQUIRED_DEV_DEPS);
    strip_deps(&mut pkg, "dependencies");
    strip_deps(&mut pkg, "devDependencies");

    let pretty = serde_json::to_string_pretty(&Value::Object(pkg))? + "\n";
    util::write_file(&path, &pretty)?;
    let _ = analysis;
    changes.push("Normalized package.json (Vite scripts + toolchain dependencies)".to_string());
    Ok(())
}

fn merge_deps(pkg: &mut Map<String, Value>, key: &str, required: &[(&str, &str)]) {
    let deps = pkg
        .entry(key)
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .unwrap();
    for (name, version) in required {
        deps.entry((*name).to_string())
            .or_insert_with(|| json!(version));
    }
}

fn strip_deps(pkg: &mut Map<String, Value>, key: &str) {
    if let Some(deps) = pkg.get_mut(key).and_then(|d| d.as_object_mut()) {
        for name in STRIP_DEPS {
            deps.remove(*name);
        }
    }
}

/// Write the standard deploy / config files into the output project.
pub fn write_deploy_files(root: &Path, site_name: &str) -> Result<Vec<String>> {
    let mut changes = Vec::new();
    util::write_file(&root.join("vercel.json"), templates::VERCEL_JSON)?;
    util::write_file(&root.join(".gitignore"), templates::GITIGNORE)?;
    util::write_file(&root.join(".env.example"), templates::ENV_EXAMPLE)?;
    util::write_file(&root.join("DEPLOY.md"), &templates::deploy_md(site_name))?;
    changes.push("Added vercel.json, .gitignore, .env.example and DEPLOY.md".to_string());
    Ok(changes)
}
