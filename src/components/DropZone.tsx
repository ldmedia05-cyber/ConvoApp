import { useEffect, useState } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { UploadCloud, FileArchive } from "lucide-react";
import { cn } from "@/lib/utils";
import { pickZip } from "@/lib/api";

export function DropZone({
  onZip,
  disabled,
}: {
  onZip: (path: string) => void;
  disabled?: boolean;
}) {
  const [hover, setHover] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    (async () => {
      unlisten = await getCurrentWebview().onDragDropEvent((event) => {
        if (disabled) return;
        const payload = event.payload as {
          type: string;
          paths?: string[];
        };
        if (payload.type === "over" || payload.type === "enter") {
          setHover(true);
        } else if (payload.type === "leave" || payload.type === "cancel") {
          setHover(false);
        } else if (payload.type === "drop") {
          setHover(false);
          const zip = (payload.paths ?? []).find((p) =>
            p.toLowerCase().endsWith(".zip")
          );
          if (zip) {
            setError(null);
            onZip(zip);
          } else {
            setError("That wasn't a .zip file. Please drop a GitHub export ZIP.");
          }
        }
      });
    })();
    return () => unlisten?.();
  }, [onZip, disabled]);

  async function browse() {
    if (disabled) return;
    const path = await pickZip();
    if (path) {
      setError(null);
      onZip(path);
    }
  }

  return (
    <div className="w-full">
      <button
        type="button"
        onClick={browse}
        disabled={disabled}
        className={cn(
          "group flex w-full flex-col items-center justify-center rounded-2xl border-2 border-dashed px-8 py-16 text-center transition-colors",
          hover
            ? "border-brand-500 bg-brand-500/10"
            : "border-slate-700 bg-slate-900/40 hover:border-brand-500/70 hover:bg-slate-900/70",
          disabled && "cursor-not-allowed opacity-60"
        )}
      >
        <div
          className={cn(
            "mb-5 grid h-16 w-16 place-items-center rounded-2xl bg-slate-800 text-brand-100 transition-transform group-hover:scale-105",
            hover && "scale-110 bg-brand-600 text-white"
          )}
        >
          {hover ? <FileArchive size={30} /> : <UploadCloud size={30} />}
        </div>
        <p className="text-lg font-semibold text-slate-100">
          Drop your GitHub export ZIP here
        </p>
        <p className="mt-1 max-w-md text-sm text-slate-400">
          Or click to browse. SiteSmith converts it into a clean, editable,
          free-to-deploy Vite + React + Tailwind site — automatically.
        </p>
      </button>
      {error && (
        <p className="mt-3 text-center text-sm text-rose-400">{error}</p>
      )}
    </div>
  );
}
