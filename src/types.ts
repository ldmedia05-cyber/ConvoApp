// TypeScript mirror of the serde model in `crates/sitesmith-core/src/model.rs`.

export type Framework =
  | "vite-react"
  | "create-react-app"
  | "next"
  | "tan-stack-start"
  | "remix"
  | "prebuilt-static"
  | "unknown";

export type ImageStatus = "present" | "downloaded" | "missing";

export interface ImageRef {
  reference: string;
  filename: string;
  usedIn: string[];
  usageHint: string;
  isRemote: boolean;
  status: ImageStatus;
}

export interface GeneratedFile {
  path: string;
  description: string;
}

export interface VerifyResult {
  ran: boolean;
  success: boolean;
  message: string;
}

export interface ConvertReport {
  outputDir: string;
  framework: Framework;
  sourceSummary: string;
  steps: string[];
  changes: string[];
  generatedFiles: GeneratedFile[];
  images: ImageRef[];
  lovablePrompt: string;
  warnings: string[];
  verify: VerifyResult;
}

export interface ConvertOptions {
  downloadRemoteImages: boolean;
  verifyBuild: boolean;
  networkTimeoutSecs: number;
}

export type Phase =
  | "analyze"
  | "convert"
  | "externalize"
  | "scan-images"
  | "deploy-prep"
  | "verify"
  | "done";

export interface ProgressUpdate {
  phase: Phase;
  message: string;
  fraction: number;
}

export const FRAMEWORK_LABELS: Record<Framework, string> = {
  "vite-react": "Vite + React",
  "create-react-app": "Create React App",
  next: "Next.js",
  "tan-stack-start": "TanStack Start",
  remix: "Remix",
  "prebuilt-static": "Pre-built static site",
  unknown: "Unknown",
};
