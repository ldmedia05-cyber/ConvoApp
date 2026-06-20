//! Unit tests for the smaller, pure helpers.

use sitesmith_core::model::{ImageRef, ImageStatus};
use sitesmith_core::prompt::lovable_prompt;
use sitesmith_core::util::{extension_of, safe_filename};

#[test]
fn safe_filename_handles_paths_queries_and_urls() {
    assert_eq!(safe_filename("/images/hero.jpg"), "hero.jpg");
    assert_eq!(safe_filename("./assets/My Photo.PNG"), "my-photo.png");
    assert_eq!(
        safe_filename("https://cdn.example.com/a/b/pic.webp?w=800&q=80"),
        "pic.webp"
    );
    // No extension -> defaults to .png with a sanitized stem.
    assert_eq!(
        safe_filename("https://images.unsplash.com/photo-123?w=800"),
        "photo-123.png"
    );
}

#[test]
fn extension_of_only_matches_image_extensions() {
    assert_eq!(extension_of("a/b/c.JPG"), Some("jpg".to_string()));
    assert_eq!(extension_of("logo.svg"), Some("svg".to_string()));
    assert_eq!(extension_of("script.js"), None);
    assert_eq!(extension_of("noext"), None);
}

#[test]
fn lovable_prompt_empty_when_nothing_missing() {
    let imgs = vec![ImageRef {
        reference: "/images/hero.jpg".into(),
        filename: "hero.jpg".into(),
        used_in: vec!["src/App.tsx".into()],
        usage_hint: "hero".into(),
        is_remote: false,
        status: ImageStatus::Present,
    }];
    assert!(lovable_prompt(&imgs).is_empty());
}

#[test]
fn lovable_prompt_lists_missing_files() {
    let imgs = vec![
        ImageRef {
            reference: "/images/hero.jpg".into(),
            filename: "hero.jpg".into(),
            used_in: vec!["src/App.tsx".into()],
            usage_hint: "hero".into(),
            is_remote: false,
            status: ImageStatus::Present,
        },
        ImageRef {
            reference: "/images/menu-cortado.jpg".into(),
            filename: "menu-cortado.jpg".into(),
            used_in: vec!["src/App.tsx".into()],
            usage_hint: "menu item (in src/App.tsx)".into(),
            is_remote: false,
            status: ImageStatus::Missing,
        },
    ];
    let prompt = lovable_prompt(&imgs);
    assert!(prompt.contains("public/images/menu-cortado.jpg"));
    assert!(!prompt.contains("hero.jpg"), "present images are not requested");
    assert!(prompt.contains("connected GitHub repository"));
}
