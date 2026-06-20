//! Externalize editable content into `src/data/content.js` and
//! `src/data/products.js` so non-technical users can edit text, prices, links
//! and images without touching React code.

use anyhow::Result;
use std::path::Path;

use crate::analyze::Analysis;
use crate::model::{GeneratedFile, ImageRef, ImageStatus};
use crate::util;

/// Words that mark an image as decorative rather than a "product" image.
const DECORATIVE: &[&str] = &[
    "logo", "favicon", "icon", "bg", "background", "hero", "banner", "pattern", "texture",
];

pub fn externalize(
    root: &Path,
    analysis: &Analysis,
    images: &[ImageRef],
) -> Result<Vec<GeneratedFile>> {
    let site_name = site_name(analysis);

    // Pick a hero image if one is available.
    let hero_image = images
        .iter()
        .find(|i| {
            i.filename.to_lowercase().contains("hero")
                && !matches!(i.status, ImageStatus::Missing)
        })
        .map(|i| format!("/images/{}", i.filename))
        .unwrap_or_else(|| "/images/placeholder.png".to_string());

    // Build product entries from non-decorative images that exist.
    let product_images: Vec<&ImageRef> = images
        .iter()
        .filter(|i| !matches!(i.status, ImageStatus::Missing))
        .filter(|i| {
            let stem = i.filename.to_lowercase();
            !DECORATIVE.iter().any(|d| stem.contains(d))
        })
        .collect();

    let content_js = render_content_js(&site_name, &hero_image);
    let products_js = render_products_js(&product_images);

    let data_dir = root.join("src").join("data");
    util::write_file(&data_dir.join("content.js"), &content_js)?;
    util::write_file(&data_dir.join("products.js"), &products_js)?;

    Ok(vec![
        GeneratedFile {
            path: "src/data/content.js".to_string(),
            description: "Site name, navigation, hero text, links and footer — edit these strings to change your site copy.".to_string(),
        },
        GeneratedFile {
            path: "src/data/products.js".to_string(),
            description: "Product / menu items: name, description, price and image. Add or remove entries here.".to_string(),
        },
    ])
}

fn site_name(analysis: &Analysis) -> String {
    if let Some(t) = &analysis.title {
        if !t.is_empty() {
            return t.clone();
        }
    }
    if let Some(n) = &analysis.package_name {
        return prettify(n);
    }
    "My Site".to_string()
}

fn prettify(name: &str) -> String {
    let cleaned = name.trim_start_matches('@').replace(['-', '_', '/'], " ");
    cleaned
        .split_whitespace()
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn render_content_js(site_name: &str, hero_image: &str) -> String {
    let name = js_string(site_name);
    format!(
        r##"// Editable site content.
// Change any of these values to update your site -- no coding required.
// Images live in /public/images. Reference them as "/images/your-file.jpg".

export const content = {{
  siteName: {name},
  nav: [
    {{ label: "Home", href: "#home" }},
    {{ label: "About", href: "#about" }},
    {{ label: "Contact", href: "#contact" }},
  ],
  hero: {{
    title: {name},
    subtitle: "Edit this tagline in src/data/content.js.",
    ctaLabel: "Get started",
    ctaHref: "#contact",
    image: "{hero_image}",
  }},
  footer: "(c) " + new Date().getFullYear() + " {footer_name}. All rights reserved.",
}};

export default content;
"##,
        name = name,
        hero_image = hero_image,
        footer_name = site_name.replace('"', "'"),
    )
}

fn render_products_js(product_images: &[&ImageRef]) -> String {
    let mut items = String::new();

    if product_images.is_empty() {
        // Provide editable sample items so the structure is obvious.
        for (i, sample) in [
            ("First item", "A short description of this item."),
            ("Second item", "Another short description."),
            ("Third item", "One more description."),
        ]
        .iter()
        .enumerate()
        {
            items.push_str(&format!(
                "  {{\n    id: {id},\n    name: {name},\n    description: {desc},\n    price: \"$0.00\",\n    image: \"/images/placeholder.png\",\n  }},\n",
                id = i + 1,
                name = js_string(sample.0),
                desc = js_string(sample.1),
            ));
        }
    } else {
        for (i, img) in product_images.iter().enumerate() {
            let display = title_from_filename(&img.filename);
            items.push_str(&format!(
                "  {{\n    id: {id},\n    name: {name},\n    description: \"Edit this description in src/data/products.js.\",\n    price: \"$0.00\",\n    image: {image},\n  }},\n",
                id = i + 1,
                name = js_string(&display),
                image = js_string(&format!("/images/{}", img.filename)),
            ));
        }
    }

    format!(
        r#"// Editable product / menu data.
// Add, remove or edit items below. Each "image" path points into /public/images.

export const products = [
{items}];

export default products;
"#,
        items = items
    )
}

fn title_from_filename(filename: &str) -> String {
    let stem = filename.rsplit_once('.').map(|(s, _)| s).unwrap_or(filename);
    prettify(stem)
}

/// JSON-encode a string so it is a safe JS string literal.
fn js_string(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| format!("\"{}\"", s.replace('"', "\\\"")))
}
