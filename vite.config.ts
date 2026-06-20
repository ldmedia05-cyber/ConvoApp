import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import path from "node:path";

// Vite config for the SiteSmith desktop UI (runs inside the Tauri webview).
export default defineConfig({
  plugins: [react()],
  // Tauri expects a fixed dev port and a clean console.
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
  },
  resolve: {
    alias: {
      "@": path.resolve(__dirname, "./src"),
    },
  },
  build: {
    outDir: "dist",
    target: "es2021",
    sourcemap: false,
  },
});
