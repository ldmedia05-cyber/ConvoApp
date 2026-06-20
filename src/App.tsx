import { useEffect, useRef, useState, type ReactNode } from "react";
import { Hammer, Sparkles, TriangleAlert, Wifi } from "lucide-react";
import { DropZone } from "@/components/DropZone";
import { ProgressView } from "@/components/ProgressView";
import { Results } from "@/components/Results";
import { Button } from "@/components/ui/button";
import {
  convertZip,
  listenProgress,
  npmAvailable,
} from "@/lib/api";
import { basename } from "@/lib/utils";
import type { ConvertReport, ProgressUpdate } from "@/types";

type Stage = "idle" | "running" | "done" | "error";

export default function App() {
  const [stage, setStage] = useState<Stage>("idle");
  const [fileName, setFileName] = useState("");
  const [progress, setProgress] = useState<ProgressUpdate | null>(null);
  const [report, setReport] = useState<ConvertReport | null>(null);
  const [errorMsg, setErrorMsg] = useState("");
  const [npmReady, setNpmReady] = useState(false);

  const [verifyBuild, setVerifyBuild] = useState(false);
  const [downloadRemote, setDownloadRemote] = useState(true);

  const verifyRef = useRef(verifyBuild);
  const downloadRef = useRef(downloadRemote);
  verifyRef.current = verifyBuild;
  downloadRef.current = downloadRemote;

  useEffect(() => {
    npmAvailable().then(setNpmReady);
  }, []);

  async function start(path: string) {
    setFileName(basename(path));
    setProgress(null);
    setReport(null);
    setErrorMsg("");
    setStage("running");

    const unlisten = await listenProgress(setProgress);
    try {
      const result = await convertZip(path, {
        verifyBuild: verifyRef.current,
        downloadRemoteImages: downloadRef.current,
        networkTimeoutSecs: 15,
      });
      setReport(result);
      setStage("done");
    } catch (e) {
      setErrorMsg((e as Error).message);
      setStage("error");
    } finally {
      unlisten();
    }
  }

  function reset() {
    setStage("idle");
    setReport(null);
    setProgress(null);
    setErrorMsg("");
    setFileName("");
  }

  return (
    <div className="flex min-h-screen flex-col bg-slate-950 text-slate-100">
      <Header />

      <main className="flex flex-1 flex-col items-center justify-center px-6 py-8">
        {stage === "idle" && (
          <div className="w-full max-w-2xl space-y-6 animate-fade-in">
            <DropZone onZip={start} />
            <Options
              npmReady={npmReady}
              verifyBuild={verifyBuild}
              setVerifyBuild={setVerifyBuild}
              downloadRemote={downloadRemote}
              setDownloadRemote={setDownloadRemote}
            />
          </div>
        )}

        {stage === "running" && (
          <ProgressView fileName={fileName} update={progress} />
        )}

        {stage === "done" && report && (
          <Results
            report={report}
            fileName={fileName}
            npmReady={npmReady}
            onReset={reset}
          />
        )}

        {stage === "error" && (
          <div className="mx-auto max-w-md animate-fade-in text-center">
            <TriangleAlert className="mx-auto text-rose-400" size={40} />
            <h2 className="mt-4 text-lg font-semibold">Conversion failed</h2>
            <p className="mt-2 text-sm text-slate-400">{errorMsg}</p>
            <Button className="mt-6" onClick={reset}>
              Try another file
            </Button>
          </div>
        )}
      </main>

      <Footer />
    </div>
  );
}

function Header() {
  return (
    <header className="flex items-center gap-3 border-b border-slate-800 px-6 py-4">
      <div className="grid h-9 w-9 place-items-center rounded-xl bg-brand-600 text-white">
        <Sparkles size={18} />
      </div>
      <div>
        <h1 className="text-base font-semibold leading-tight">SiteSmith</h1>
        <p className="text-xs text-slate-400">
          Lovable / GitHub export → clean static site
        </p>
      </div>
    </header>
  );
}

function Options({
  npmReady,
  verifyBuild,
  setVerifyBuild,
  downloadRemote,
  setDownloadRemote,
}: {
  npmReady: boolean;
  verifyBuild: boolean;
  setVerifyBuild: (v: boolean) => void;
  downloadRemote: boolean;
  setDownloadRemote: (v: boolean) => void;
}) {
  return (
    <div className="flex flex-col gap-3 rounded-xl border border-slate-800 bg-slate-900/40 p-4 sm:flex-row sm:items-center sm:justify-between">
      <Toggle
        checked={downloadRemote}
        onChange={setDownloadRemote}
        icon={<Wifi size={15} />}
        label="Download remote images"
        hint="Fetch images hosted on a CDN / URL into the project."
      />
      <Toggle
        checked={verifyBuild && npmReady}
        onChange={setVerifyBuild}
        disabled={!npmReady}
        icon={<Hammer size={15} />}
        label="Verify build"
        hint={
          npmReady
            ? "Runs npm install && npm run build after converting."
            : "Install Node.js to enable the build check."
        }
      />
    </div>
  );
}

function Toggle({
  checked,
  onChange,
  label,
  hint,
  icon,
  disabled,
}: {
  checked: boolean;
  onChange: (v: boolean) => void;
  label: string;
  hint: string;
  icon: ReactNode;
  disabled?: boolean;
}) {
  return (
    <label
      className={`flex flex-1 cursor-pointer items-start gap-3 ${
        disabled ? "cursor-not-allowed opacity-50" : ""
      }`}
    >
      <input
        type="checkbox"
        className="mt-1 h-4 w-4 accent-brand-600"
        checked={checked}
        disabled={disabled}
        onChange={(e) => onChange(e.target.checked)}
      />
      <span>
        <span className="flex items-center gap-1.5 text-sm font-medium text-slate-200">
          {icon}
          {label}
        </span>
        <span className="text-xs text-slate-400">{hint}</span>
      </span>
    </label>
  );
}

function Footer() {
  return (
    <footer className="border-t border-slate-800 px-6 py-3 text-center text-xs text-slate-500">
      Free &amp; offline-friendly. Your files never leave your computer (except
      optional image downloads). No secrets are ever written.
    </footer>
  );
}
