//! Serializable data model shared by the CLI, the Tauri commands and the React UI.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Options controlling a conversion run.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvertOptions {
    /// Attempt to download remote (http/https) image references locally.
    /// Disabled in tests for determinism; enabled by the app/CLI by default.
    pub download_remote_images: bool,
    /// Run `npm install && npm run build` against the output to verify it.
    pub verify_build: bool,
    /// Network timeout (seconds) when downloading remote images.
    pub network_timeout_secs: u64,
}

impl Default for ConvertOptions {
    fn default() -> Self {
        Self {
            download_remote_images: true,
            verify_build: false,
            network_timeout_secs: 15,
        }
    }
}

/// Detected framework of the uploaded project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Framework {
    ViteReact,
    CreateReactApp,
    Next,
    TanStackStart,
    Remix,
    /// A pre-built site (only a `dist`/`build` folder, no obvious source).
    PrebuiltStatic,
    Unknown,
}

impl Framework {
    pub fn label(&self) -> &'static str {
        match self {
            Framework::ViteReact => "Vite + React",
            Framework::CreateReactApp => "Create React App",
            Framework::Next => "Next.js",
            Framework::TanStackStart => "TanStack Start",
            Framework::Remix => "Remix",
            Framework::PrebuiltStatic => "Pre-built static site",
            Framework::Unknown => "Unknown",
        }
    }
}

/// How an image reference was resolved during the scan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ImageStatus {
    /// File was found in the upload and copied into `public/images/`.
    Present,
    /// A remote URL that was successfully downloaded locally.
    Downloaded,
    /// Referenced but no local file existed and it could not be fetched.
    /// A placeholder was generated so the build still succeeds.
    Missing,
}

/// A single image reference discovered while scanning the project.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageRef {
    /// The exact reference string as written in the source (e.g. `/images/hero.jpg`).
    pub reference: String,
    /// The normalized target filename under `public/images/` (e.g. `hero.jpg`).
    pub filename: String,
    /// Where the reference was found (relative to the output project root).
    pub used_in: Vec<String>,
    /// A friendly, human-readable hint of where it is used (e.g. "hero section").
    pub usage_hint: String,
    /// Whether the reference was an absolute remote URL.
    pub is_remote: bool,
    /// Resolution status.
    pub status: ImageStatus,
}

/// A single externalized data file the user can edit.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratedFile {
    pub path: String,
    pub description: String,
}

/// Result of the optional verification build.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyResult {
    pub ran: bool,
    pub success: bool,
    pub message: String,
}

/// The full report returned by a conversion.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvertReport {
    /// Absolute path to the generated static project.
    pub output_dir: PathBuf,
    /// Detected source framework.
    pub framework: Framework,
    /// Human-readable summary of the source detection.
    pub source_summary: String,
    /// Steps performed, in order, for display in the UI.
    pub steps: Vec<String>,
    /// Notable changes made during conversion.
    pub changes: Vec<String>,
    /// Files generated for editable content.
    pub generated_files: Vec<GeneratedFile>,
    /// All discovered image references.
    pub images: Vec<ImageRef>,
    /// Ready-to-paste prompt for Lovable (empty if nothing is missing).
    pub lovable_prompt: String,
    /// Non-fatal warnings surfaced to the user.
    pub warnings: Vec<String>,
    /// Optional build verification result.
    pub verify: VerifyResult,
}

impl ConvertReport {
    pub fn present_count(&self) -> usize {
        self.images
            .iter()
            .filter(|i| matches!(i.status, ImageStatus::Present | ImageStatus::Downloaded))
            .count()
    }

    pub fn missing_count(&self) -> usize {
        self.images
            .iter()
            .filter(|i| matches!(i.status, ImageStatus::Missing))
            .count()
    }

    pub fn missing_images(&self) -> impl Iterator<Item = &ImageRef> {
        self.images
            .iter()
            .filter(|i| matches!(i.status, ImageStatus::Missing))
    }
}

/// Progress phases reported to the UI during conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    Analyze,
    Convert,
    Externalize,
    ScanImages,
    DeployPrep,
    Verify,
    Done,
}

impl Phase {
    pub fn label(&self) -> &'static str {
        match self {
            Phase::Analyze => "Analyzing project",
            Phase::Convert => "Converting to static Vite + React",
            Phase::Externalize => "Externalizing content",
            Phase::ScanImages => "Scanning images",
            Phase::DeployPrep => "Preparing deploy files",
            Phase::Verify => "Verifying build",
            Phase::Done => "Done",
        }
    }
}

/// A progress update emitted by the engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressUpdate {
    pub phase: Phase,
    pub message: String,
    /// 0.0 - 1.0 overall progress.
    pub fraction: f32,
}
