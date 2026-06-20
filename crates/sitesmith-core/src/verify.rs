//! Optional build verification: shells out to the user's installed npm to run
//! `npm install` and `npm run build` against the converted project.

use crate::model::VerifyResult;
use std::path::Path;
use std::process::Command;

/// Detect whether a Node/npm toolchain is available on PATH.
pub fn npm_available() -> bool {
    which("npm").is_some()
}

fn which(bin: &str) -> Option<String> {
    let candidates = if cfg!(windows) {
        vec![format!("{bin}.cmd"), format!("{bin}.exe"), bin.to_string()]
    } else {
        vec![bin.to_string()]
    };
    for c in candidates {
        if Command::new(&c).arg("--version").output().is_ok() {
            return Some(c);
        }
    }
    None
}

/// Run `npm install` then `npm run build` in `project_dir`.
pub fn verify_build(project_dir: &Path) -> VerifyResult {
    let Some(npm) = which("npm") else {
        return VerifyResult {
            ran: false,
            success: false,
            message: "Node/npm was not found on this computer. Install Node.js from https://nodejs.org to enable the optional build check. The converted project is still ready to use.".to_string(),
        };
    };

    let install = Command::new(&npm)
        .args(["install", "--no-audit", "--no-fund"])
        .current_dir(project_dir)
        .output();
    match install {
        Ok(out) if !out.status.success() => {
            return VerifyResult {
                ran: true,
                success: false,
                message: format!(
                    "`npm install` failed:\n{}",
                    tail(&String::from_utf8_lossy(&out.stderr), 40)
                ),
            };
        }
        Err(e) => {
            return VerifyResult {
                ran: true,
                success: false,
                message: format!("Could not run npm install: {e}"),
            };
        }
        _ => {}
    }

    let build = Command::new(&npm)
        .args(["run", "build"])
        .current_dir(project_dir)
        .output();
    match build {
        Ok(out) if out.status.success() => VerifyResult {
            ran: true,
            success: true,
            message: "npm run build succeeded — the converted site compiles cleanly.".to_string(),
        },
        Ok(out) => VerifyResult {
            ran: true,
            success: false,
            message: format!(
                "`npm run build` reported errors:\n{}",
                tail(&String::from_utf8_lossy(&out.stderr), 40)
            ),
        },
        Err(e) => VerifyResult {
            ran: true,
            success: false,
            message: format!("Could not run npm run build: {e}"),
        },
    }
}

fn tail(s: &str, lines: usize) -> String {
    let all: Vec<&str> = s.lines().collect();
    let start = all.len().saturating_sub(lines);
    all[start..].join("\n")
}
