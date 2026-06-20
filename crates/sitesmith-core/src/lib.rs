//! SiteSmith conversion engine.
//!
//! Turns a Lovable/GitHub export ZIP into a clean, editable, free-to-deploy
//! static **Vite + React + Tailwind** site. The engine is intentionally free
//! of any Tauri/desktop dependencies so it can be unit-tested and run headless
//! (see the `sitesmith` binary) in any environment.
//!
//! High-level entry point: [`convert`].

pub mod analyze;
pub mod content;
pub mod convert;
pub mod extract;
pub mod images;
pub mod model;
pub mod pack;
pub mod prompt;
pub mod scaffold;
pub mod templates;
pub mod util;
pub mod verify;

pub use convert::convert;
pub use model::{
    ConvertOptions, ConvertReport, Framework, GeneratedFile, ImageRef, ImageStatus, Phase,
    ProgressUpdate, VerifyResult,
};
