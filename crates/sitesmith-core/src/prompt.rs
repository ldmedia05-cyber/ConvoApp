//! Generation of the copy-paste Lovable prompt and the MISSING_IMAGES.md file.

use crate::model::{ImageRef, ImageStatus};

/// Build the ready-to-paste Lovable prompt for the missing images.
/// Returns an empty string when nothing is missing.
pub fn lovable_prompt(images: &[ImageRef]) -> String {
    let missing: Vec<&ImageRef> = images
        .iter()
        .filter(|i| matches!(i.status, ImageStatus::Missing))
        .collect();
    if missing.is_empty() {
        return String::new();
    }

    let mut out = String::new();
    out.push_str(
        "Please add the following image files to the GitHub repo under `public/images/` and \
commit them so they are included in the next export. Keep the exact filenames listed below. \
Commit directly to the connected GitHub repository.\n\n",
    );
    for img in &missing {
        out.push_str(&format!("- `public/images/{}` — {}\n", img.filename, img.usage_hint));
    }
    out.push_str(
        "\nIf an image was originally a remote/generated image, recreate it as a real file at \
the same path and the same filename so the static export bundles it. Do not change any other \
filenames or paths.",
    );
    out
}

/// Build the MISSING_IMAGES.md document written into the output project.
pub fn missing_images_md(images: &[ImageRef], prompt: &str) -> String {
    let missing: Vec<&ImageRef> = images
        .iter()
        .filter(|i| matches!(i.status, ImageStatus::Missing))
        .collect();

    let mut md = String::from("# Missing images\n\n");

    if missing.is_empty() {
        md.push_str(
            "Good news — every image referenced by your project was found and copied into \
`public/images/`. Nothing is missing, so there is nothing to ask Lovable for.\n",
        );
        return md;
    }

    md.push_str(&format!(
        "Your project references **{}** image{} that {} not included in the upload. The site \
still builds: each one now uses a clearly-marked placeholder in `public/images/`. To get the \
real images, paste the prompt below into Lovable.\n\n",
        missing.len(),
        if missing.len() == 1 { "" } else { "s" },
        if missing.len() == 1 { "was" } else { "were" },
    ));

    md.push_str("## What's missing\n\n");
    md.push_str("| Expected file | Where it's used |\n|---|---|\n");
    for img in &missing {
        let used = if img.used_in.is_empty() {
            img.usage_hint.clone()
        } else {
            img.used_in.join(", ")
        };
        md.push_str(&format!(
            "| `public/images/{}` | {} |\n",
            img.filename, used
        ));
    }

    md.push_str("\n## Copy-paste prompt for Lovable\n\n");
    md.push_str("```text\n");
    md.push_str(prompt);
    md.push_str("\n```\n\n");
    md.push_str(
        "After Lovable commits the files, download a fresh ZIP from GitHub and run it through \
SiteSmith again — the placeholders will be replaced with your real images.\n",
    );
    md
}
