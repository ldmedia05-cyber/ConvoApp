import { Check, Loader2 } from "lucide-react";
import { Progress } from "@/components/ui/progress";
import type { Phase, ProgressUpdate } from "@/types";
import { cn } from "@/lib/utils";

const PHASES: { key: Phase; label: string }[] = [
  { key: "analyze", label: "Analyze" },
  { key: "convert", label: "Convert to static" },
  { key: "externalize", label: "Externalize content" },
  { key: "scan-images", label: "Scan images" },
  { key: "deploy-prep", label: "Deploy prep" },
  { key: "verify", label: "Verify build" },
];

function phaseIndex(phase: Phase): number {
  if (phase === "done") return PHASES.length;
  const i = PHASES.findIndex((p) => p.key === phase);
  return i < 0 ? 0 : i;
}

export function ProgressView({
  fileName,
  update,
}: {
  fileName: string;
  update: ProgressUpdate | null;
}) {
  const current = update ? phaseIndex(update.phase) : 0;
  const pct = update ? Math.round(update.fraction * 100) : 0;

  return (
    <div className="mx-auto w-full max-w-xl animate-fade-in">
      <div className="mb-2 flex items-center justify-between text-sm text-slate-400">
        <span className="truncate">Converting {fileName}</span>
        <span>{pct}%</span>
      </div>
      <Progress value={pct} />
      <p className="mt-3 text-center text-sm text-slate-300">
        {update?.message ?? "Starting…"}
      </p>

      <ul className="mt-8 space-y-2">
        {PHASES.map((p, i) => {
          const done = i < current || update?.phase === "done";
          const active = i === current && update?.phase !== "done";
          return (
            <li
              key={p.key}
              className={cn(
                "flex items-center gap-3 rounded-lg px-3 py-2 text-sm",
                active && "bg-slate-800/70 text-slate-100",
                done ? "text-emerald-300" : "text-slate-400"
              )}
            >
              <span
                className={cn(
                  "grid h-6 w-6 place-items-center rounded-full border",
                  done
                    ? "border-emerald-500/40 bg-emerald-500/15"
                    : active
                      ? "border-brand-500/50 bg-brand-500/15"
                      : "border-slate-700"
                )}
              >
                {done ? (
                  <Check size={14} />
                ) : active ? (
                  <Loader2 size={14} className="animate-spin text-brand-200" />
                ) : (
                  <span className="text-xs">{i + 1}</span>
                )}
              </span>
              {p.label}
            </li>
          );
        })}
      </ul>
    </div>
  );
}
