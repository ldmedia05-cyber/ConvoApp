import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import type {
  ConvertOptions,
  ConvertReport,
  ProgressUpdate,
  VerifyResult,
} from "@/types";

const PROGRESS_EVENT = "sitesmith://progress";

function toError(e: unknown): Error {
  if (e && typeof e === "object" && "message" in e) {
    return new Error(String((e as { message: unknown }).message));
  }
  return new Error(typeof e === "string" ? e : "Something went wrong.");
}

export async function pickZip(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    directory: false,
    filters: [{ name: "Project export", extensions: ["zip"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function listenProgress(
  cb: (u: ProgressUpdate) => void
): Promise<UnlistenFn> {
  return listen<ProgressUpdate>(PROGRESS_EVENT, (event) => cb(event.payload));
}

export async function convertZip(
  inputPath: string,
  options: ConvertOptions
): Promise<ConvertReport> {
  try {
    return await invoke<ConvertReport>("convert_zip", { inputPath, options });
  } catch (e) {
    throw toError(e);
  }
}

export async function verifyOutput(outputDir: string): Promise<VerifyResult> {
  try {
    return await invoke<VerifyResult>("verify_output", { outputDir });
  } catch (e) {
    throw toError(e);
  }
}

export async function exportZip(
  outputDir: string,
  suggestedName: string
): Promise<string | null> {
  const dest = await save({
    defaultPath: suggestedName,
    filters: [{ name: "ZIP archive", extensions: ["zip"] }],
  });
  if (!dest) return null;
  try {
    return await invoke<string>("export_zip", { outputDir, dest });
  } catch (e) {
    throw toError(e);
  }
}

export async function openPath(path: string): Promise<void> {
  try {
    await invoke("open_path", { path });
  } catch (e) {
    throw toError(e);
  }
}

export async function npmAvailable(): Promise<boolean> {
  try {
    return await invoke<boolean>("npm_available");
  } catch {
    return false;
  }
}
