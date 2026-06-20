//! SiteSmith desktop application (Tauri v2).
//!
//! Thin native shell around the `sitesmith-core` conversion engine. All heavy
//! lifting (unzip, analyze, convert, image scan, packaging) lives in the core
//! crate so it can be tested headlessly; this layer only wires it to the UI.

use std::path::PathBuf;

use serde::Serialize;
use sitesmith_core::model::{ConvertOptions, ConvertReport, ProgressUpdate, VerifyResult};
use tauri::{AppHandle, Emitter, Manager};

/// Event channel the UI subscribes to for live progress updates.
const PROGRESS_EVENT: &str = "sitesmith://progress";

#[derive(Debug, Serialize)]
struct CommandError {
    message: String,
}

impl From<anyhow::Error> for CommandError {
    fn from(e: anyhow::Error) -> Self {
        Self {
            message: format!("{e:#}"),
        }
    }
}

impl From<String> for CommandError {
    fn from(message: String) -> Self {
        Self { message }
    }
}

/// Compute a fresh, isolated output directory under the app data folder.
fn new_output_dir(app: &AppHandle) -> Result<PathBuf, CommandError> {
    let base = app
        .path()
        .app_local_data_dir()
        .map_err(|e| CommandError::from(e.to_string()))?
        .join("conversions");
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let dir = base.join(format!("site-{stamp}"));
    std::fs::create_dir_all(&dir).map_err(|e| CommandError::from(e.to_string()))?;
    Ok(dir)
}

/// Convert an uploaded ZIP (or folder) into a static Vite + React + Tailwind site.
/// Emits `sitesmith://progress` events while running.
#[tauri::command]
async fn convert_zip(
    app: AppHandle,
    input_path: String,
    options: Option<ConvertOptions>,
) -> Result<ConvertReport, CommandError> {
    let options = options.unwrap_or_default();
    let input = PathBuf::from(input_path);
    if !input.exists() {
        return Err(CommandError::from(format!(
            "File not found: {}",
            input.display()
        )));
    }
    let output_dir = new_output_dir(&app)?;
    let app_for_progress = app.clone();

    let result = tauri::async_runtime::spawn_blocking(move || {
        let mut emit = |u: ProgressUpdate| {
            let _ = app_for_progress.emit(PROGRESS_EVENT, u);
        };
        sitesmith_core::convert(&input, &output_dir, &options, &mut emit)
    })
    .await
    .map_err(|e| CommandError::from(e.to_string()))?;

    result.map_err(CommandError::from)
}

/// Run `npm install && npm run build` against a converted project.
#[tauri::command]
async fn verify_output(output_dir: String) -> Result<VerifyResult, CommandError> {
    let dir = PathBuf::from(output_dir);
    let result = tauri::async_runtime::spawn_blocking(move || {
        sitesmith_core::verify::verify_build(&dir)
    })
    .await
    .map_err(|e| CommandError::from(e.to_string()))?;
    Ok(result)
}

/// Package a converted project directory into a downloadable ZIP at `dest`.
#[tauri::command]
async fn export_zip(output_dir: String, dest: String) -> Result<String, CommandError> {
    let dir = PathBuf::from(output_dir);
    let dest_path = PathBuf::from(&dest);
    tauri::async_runtime::spawn_blocking(move || sitesmith_core::pack::zip_dir(&dir, &dest_path))
        .await
        .map_err(|e| CommandError::from(e.to_string()))?
        .map_err(CommandError::from)?;
    Ok(dest)
}

/// Reveal a path in the OS file manager.
#[tauri::command]
async fn open_path(app: AppHandle, path: String) -> Result<(), CommandError> {
    use tauri_plugin_opener::OpenerExt;
    app.opener()
        .open_path(path, None::<&str>)
        .map_err(|e| CommandError::from(e.to_string()))
}

/// Whether a Node/npm toolchain is available for the optional verify step.
#[tauri::command]
fn npm_available() -> bool {
    sitesmith_core::verify::npm_available()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init());

    // The auto-updater is opt-in (requires signing keys). Enabled with the
    // `updater` cargo feature; see README for setup.
    #[cfg(feature = "updater")]
    {
        builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    }

    builder
        .invoke_handler(tauri::generate_handler![
            convert_zip,
            verify_output,
            export_zip,
            open_path,
            npm_available
        ])
        .run(tauri::generate_context!())
        .expect("error while running SiteSmith");
}
