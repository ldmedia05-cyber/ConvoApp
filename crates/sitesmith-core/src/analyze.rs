//! Source project analysis: framework detection and a human summary.

use anyhow::Result;
use serde_json::Value;
use std::path::Path;

use crate::model::Framework;

/// Parsed facts about the source project.
#[derive(Debug, Clone)]
pub struct Analysis {
    pub framework: Framework,
    pub package_name: Option<String>,
    pub title: Option<String>,
    pub has_src_dir: bool,
    pub has_index_html: bool,
    pub summary: String,
    /// Raw dependency names (deps + devDeps) for downstream heuristics.
    pub dependencies: Vec<String>,
}

pub fn analyze(root: &Path) -> Result<Analysis> {
    let pkg_path = root.join("package.json");
    let pkg: Option<Value> = if pkg_path.is_file() {
        std::fs::read_to_string(&pkg_path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
    } else {
        None
    };

    let mut dependencies = Vec::new();
    let mut package_name = None;
    if let Some(pkg) = &pkg {
        if let Some(name) = pkg.get("name").and_then(|n| n.as_str()) {
            package_name = Some(name.to_string());
        }
        for key in ["dependencies", "devDependencies"] {
            if let Some(map) = pkg.get(key).and_then(|d| d.as_object()) {
                dependencies.extend(map.keys().cloned());
            }
        }
    }

    let dep_has = |needle: &str| dependencies.iter().any(|d| d == needle);

    let has_index_html = root.join("index.html").is_file();
    let has_src_dir = root.join("src").is_dir();

    let framework = if dep_has("next") {
        Framework::Next
    } else if dep_has("@tanstack/start") || dep_has("@tanstack/react-start") {
        Framework::TanStackStart
    } else if dep_has("@remix-run/react") || dep_has("@remix-run/node") {
        Framework::Remix
    } else if dep_has("vite") || (has_index_html && dep_has("react")) {
        Framework::ViteReact
    } else if dep_has("react-scripts") {
        Framework::CreateReactApp
    } else if pkg.is_none() && has_index_html {
        Framework::PrebuiltStatic
    } else if dep_has("react") {
        Framework::ViteReact
    } else {
        Framework::Unknown
    };

    let title = extract_title(root);

    let summary = format!(
        "Detected {}{}. {} source folder, {} root index.html.",
        framework.label(),
        package_name
            .as_ref()
            .map(|n| format!(" project \"{n}\""))
            .unwrap_or_default(),
        if has_src_dir { "Found" } else { "No" },
        if has_index_html { "found" } else { "no" },
    );

    Ok(Analysis {
        framework,
        package_name,
        title,
        has_src_dir,
        has_index_html,
        summary,
        dependencies,
    })
}

/// Try to read a human title from an existing index.html `<title>`.
fn extract_title(root: &Path) -> Option<String> {
    let html = std::fs::read_to_string(root.join("index.html")).ok()?;
    let lower = html.to_lowercase();
    let start = lower.find("<title>")? + "<title>".len();
    let end = lower[start..].find("</title>")? + start;
    let title = html[start..end].trim().to_string();
    if title.is_empty() {
        None
    } else {
        Some(title)
    }
}
