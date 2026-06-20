import { useState } from "react";
import {
  CheckCircle2,
  Copy,
  Download,
  FolderOpen,
  ImageOff,
  Images,
  RotateCcw,
  TriangleAlert,
  Wand2,
  FileText,
  Hammer,
} from "lucide-react";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";
import { basename, cn, copyToClipboard } from "@/lib/utils";
import { exportZip, openPath, verifyOutput } from "@/lib/api";
import { FRAMEWORK_LABELS, type ConvertReport, type VerifyResult } from "@/types";

export function Results({
  report,
  fileName,
  npmReady,
  onReset,
}: {
  report: ConvertReport;
  fileName: string;
  npmReady: boolean;
  onReset: () => void;
}) {
  const [copied, setCopied] = useState(false);
  const [busy, setBusy] = useState<string | null>(null);
  const [verify, setVerify] = useState<VerifyResult>(report.verify);
  const [toast, setToast] = useState<string | null>(null);

  const present = report.images.filter(
    (i) => i.status === "present" || i.status === "downloaded"
  );
  const missing = report.images.filter((i) => i.status === "missing");

  function flash(msg: string) {
    setToast(msg);
    window.setTimeout(() => setToast(null), 2500);
  }

  async function handleCopy() {
    const ok = await copyToClipboard(report.lovablePrompt);
    setCopied(ok);
    flash(ok ? "Prompt copied to clipboard" : "Copy failed — select the text manually");
    window.setTimeout(() => setCopied(false), 2000);
  }

  async function handleDownload() {
    setBusy("download");
    try {
      const suggested =
        fileName.replace(/\.zip$/i, "") + "-sitesmith.zip" || "site.zip";
      const dest = await exportZip(report.outputDir, suggested);
      if (dest) flash("Saved ZIP to " + basename(dest));
    } catch (e) {
      flash((e as Error).message);
    } finally {
      setBusy(null);
    }
  }

  async function handleOpen() {
    setBusy("open");
    try {
      await openPath(report.outputDir);
    } catch (e) {
      flash((e as Error).message);
    } finally {
      setBusy(null);
    }
  }

  async function handleVerify() {
    setBusy("verify");
    try {
      const result = await verifyOutput(report.outputDir);
      setVerify(result);
      flash(result.success ? "Build verified successfully" : "Build reported issues");
    } catch (e) {
      flash((e as Error).message);
    } finally {
      setBusy(null);
    }
  }

  return (
    <div className="mx-auto w-full max-w-3xl animate-fade-in space-y-5 pb-10">
      {/* Header */}
      <div className="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
        <div className="flex items-start gap-3">
          <CheckCircle2 className="mt-0.5 shrink-0 text-emerald-400" size={26} />
          <div>
            <h2 className="text-xl font-semibold text-slate-50">
              Your site is ready
            </h2>
            <p className="text-sm text-slate-400">{report.sourceSummary}</p>
            <div className="mt-2 flex flex-wrap gap-2">
              <Badge variant="info">{FRAMEWORK_LABELS[report.framework]}</Badge>
              <Badge variant="success">{present.length} images ready</Badge>
              {missing.length > 0 && (
                <Badge variant="warning">{missing.length} missing</Badge>
              )}
            </div>
          </div>
        </div>
        <Button variant="ghost" size="sm" onClick={onReset}>
          <RotateCcw size={15} /> Convert another
        </Button>
      </div>

      {/* Primary actions */}
      <div className="flex flex-wrap gap-3">
        <Button onClick={handleDownload} disabled={busy !== null}>
          <Download size={16} /> Download converted ZIP
        </Button>
        <Button variant="secondary" onClick={handleOpen} disabled={busy !== null}>
          <FolderOpen size={16} /> Open output folder
        </Button>
        {npmReady && !verify.ran && (
          <Button variant="outline" onClick={handleVerify} disabled={busy !== null}>
            <Hammer size={16} /> Verify build
          </Button>
        )}
      </div>

      {/* Missing images + Lovable prompt (headline) */}
      {missing.length > 0 && (
        <Card className="border-amber-500/30">
          <CardHeader>
            <CardTitle className="flex items-center gap-2 text-amber-200">
              <Wand2 size={18} /> Fix missing images with Lovable
            </CardTitle>
          </CardHeader>
          <CardContent className="space-y-4">
            <p className="text-sm text-slate-300">
              These images are referenced by your project but weren't in the ZIP.
              The site still builds (we dropped in placeholders). Paste the prompt
              below into Lovable so it commits the real files to GitHub, then
              re-export and run SiteSmith again.
            </p>

            <ul className="space-y-1.5">
              {missing.map((img) => (
                <li
                  key={img.reference}
                  className="flex items-center gap-2 text-sm text-slate-300"
                >
                  <ImageOff size={15} className="shrink-0 text-amber-400" />
                  <code className="selectable rounded bg-slate-800 px-1.5 py-0.5 text-xs text-amber-200">
                    public/images/{img.filename}
                  </code>
                  <span className="truncate text-slate-400">— {img.usageHint}</span>
                </li>
              ))}
            </ul>

            <div className="relative">
              <textarea
                readOnly
                value={report.lovablePrompt}
                className="selectable h-44 w-full resize-none rounded-lg border border-slate-700 bg-slate-950/70 p-3 pr-12 font-mono text-xs leading-relaxed text-slate-200 focus:outline-none focus:ring-2 focus:ring-brand-500"
              />
              <Button
                size="icon"
                variant="secondary"
                onClick={handleCopy}
                className="absolute right-2 top-2"
                title="Copy prompt"
              >
                {copied ? <CheckCircle2 size={16} className="text-emerald-400" /> : <Copy size={16} />}
              </Button>
            </div>
            <p className="text-xs text-slate-500">
              This prompt is also saved as <code className="text-slate-400">MISSING_IMAGES.md</code> in the output.
            </p>
          </CardContent>
        </Card>
      )}

      {/* What changed */}
      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            <FileText size={18} /> What changed
          </CardTitle>
        </CardHeader>
        <CardContent>
          <ul className="space-y-1.5 text-sm text-slate-300">
            {report.changes.map((c, i) => (
              <li key={i} className="flex gap-2">
                <span className="mt-1.5 h-1.5 w-1.5 shrink-0 rounded-full bg-brand-500" />
                {c}
              </li>
            ))}
          </ul>
          {report.generatedFiles.length > 0 && (
            <div className="mt-4 space-y-2 border-t border-slate-800 pt-4">
              <p className="text-xs font-medium uppercase tracking-wide text-slate-500">
                Editable files
              </p>
              {report.generatedFiles.map((f) => (
                <div key={f.path} className="text-sm">
                  <code className="selectable text-brand-200">{f.path}</code>
                  <span className="text-slate-400"> — {f.description}</span>
                </div>
              ))}
            </div>
          )}
        </CardContent>
      </Card>

      {/* Image inventory */}
      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            <Images size={18} /> Images ({report.images.length})
          </CardTitle>
        </CardHeader>
        <CardContent>
          <div className="grid gap-2 sm:grid-cols-2">
            {report.images.map((img) => (
              <div
                key={img.reference}
                className="flex items-center justify-between gap-2 rounded-lg border border-slate-800 bg-slate-900/40 px-3 py-2"
              >
                <span className="truncate text-sm text-slate-200" title={img.reference}>
                  {img.filename}
                </span>
                <StatusBadge status={img.status} />
              </div>
            ))}
          </div>
        </CardContent>
      </Card>

      {/* Warnings */}
      {report.warnings.length > 0 && (
        <Card className="border-amber-500/30">
          <CardContent className="pt-5">
            <div className="flex items-start gap-2 text-sm text-amber-200">
              <TriangleAlert size={18} className="mt-0.5 shrink-0" />
              <ul className="space-y-1">
                {report.warnings.map((w, i) => (
                  <li key={i}>{w}</li>
                ))}
              </ul>
            </div>
          </CardContent>
        </Card>
      )}

      {/* Verify result */}
      {verify.ran && (
        <Card className={cn(verify.success ? "border-emerald-500/30" : "border-rose-500/30")}>
          <CardContent className="pt-5">
            <div className="flex items-start gap-2 text-sm">
              <Hammer
                size={18}
                className={cn("mt-0.5 shrink-0", verify.success ? "text-emerald-400" : "text-rose-400")}
              />
              <pre className="selectable whitespace-pre-wrap font-mono text-xs text-slate-300">
                {verify.message}
              </pre>
            </div>
          </CardContent>
        </Card>
      )}

      {toast && (
        <div className="fixed bottom-5 left-1/2 z-50 -translate-x-1/2 rounded-lg border border-slate-700 bg-slate-900 px-4 py-2 text-sm text-slate-100 shadow-lg animate-fade-in">
          {toast}
        </div>
      )}
    </div>
  );
}

function StatusBadge({ status }: { status: ConvertReport["images"][number]["status"] }) {
  if (status === "missing")
    return <Badge variant="warning">placeholder</Badge>;
  if (status === "downloaded")
    return <Badge variant="info">downloaded</Badge>;
  return <Badge variant="success">present</Badge>;
}
