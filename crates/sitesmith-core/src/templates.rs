//! Static file templates used when scaffolding the converted project.

pub fn index_html(title: &str) -> String {
    format!(
        r#"<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <link rel="icon" type="image/svg+xml" href="/favicon.svg" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>{title}</title>
  </head>
  <body>
    <div id="root"></div>
    <script type="module" src="/src/main.tsx"></script>
  </body>
</html>
"#
    )
}

pub const MAIN_TSX: &str = r#"import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import "./index.css";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>
);
"#;

pub const INDEX_CSS: &str = r#"@tailwind base;
@tailwind components;
@tailwind utilities;

:root {
  color-scheme: light dark;
}

html,
body,
#root {
  min-height: 100%;
  margin: 0;
}

body {
  font-family: ui-sans-serif, system-ui, -apple-system, "Segoe UI", Roboto,
    Helvetica, Arial, sans-serif;
}
"#;

/// A minimal but pleasant fallback App used only when the source has no
/// usable entry component. It reads from the externalized content file.
pub const FALLBACK_APP_TSX: &str = r#"import { content } from "./data/content";
import { products } from "./data/products";

export default function App() {
  return (
    <main className="min-h-screen bg-white text-slate-900">
      <header className="border-b border-slate-200">
        <div className="mx-auto flex max-w-5xl items-center justify-between px-6 py-4">
          <span className="text-lg font-semibold">{content.siteName}</span>
          <nav className="hidden gap-6 text-sm text-slate-600 sm:flex">
            {content.nav.map((item) => (
              <a key={item.href} href={item.href} className="hover:text-slate-900">
                {item.label}
              </a>
            ))}
          </nav>
        </div>
      </header>

      <section className="mx-auto max-w-5xl px-6 py-20 text-center">
        <h1 className="text-4xl font-bold tracking-tight sm:text-5xl">
          {content.hero.title}
        </h1>
        <p className="mx-auto mt-4 max-w-2xl text-lg text-slate-600">
          {content.hero.subtitle}
        </p>
        <a
          href={content.hero.ctaHref}
          className="mt-8 inline-block rounded-lg bg-slate-900 px-6 py-3 text-white"
        >
          {content.hero.ctaLabel}
        </a>
      </section>

      {products.length > 0 && (
        <section className="mx-auto max-w-5xl px-6 pb-20">
          <div className="grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
            {products.map((product) => (
              <article
                key={product.id}
                className="overflow-hidden rounded-xl border border-slate-200"
              >
                <img
                  src={product.image}
                  alt={product.name}
                  className="h-44 w-full object-cover"
                />
                <div className="p-4">
                  <h3 className="font-semibold">{product.name}</h3>
                  <p className="mt-1 text-sm text-slate-600">{product.description}</p>
                  <p className="mt-2 font-medium">{product.price}</p>
                </div>
              </article>
            ))}
          </div>
        </section>
      )}

      <footer className="border-t border-slate-200 py-8 text-center text-sm text-slate-500">
        {content.footer}
      </footer>
    </main>
  );
}
"#;

pub const VITE_CONFIG_TS: &str = r#"import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import path from "node:path";

// https://vitejs.dev/config/
export default defineConfig({
  plugins: [react()],
  resolve: {
    alias: {
      "@": path.resolve(__dirname, "./src"),
    },
  },
  build: {
    outDir: "dist",
    sourcemap: false,
  },
});
"#;

pub const TAILWIND_CONFIG_JS: &str = r#"/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{js,ts,jsx,tsx}"],
  theme: {
    extend: {},
  },
  plugins: [],
};
"#;

pub const POSTCSS_CONFIG_JS: &str = r#"export default {
  plugins: {
    tailwindcss: {},
    autoprefixer: {},
  },
};
"#;

pub const TSCONFIG_JSON: &str = r#"{
  "compilerOptions": {
    "target": "ES2020",
    "useDefineForClassFields": true,
    "lib": ["ES2020", "DOM", "DOM.Iterable"],
    "module": "ESNext",
    "skipLibCheck": true,
    "moduleResolution": "bundler",
    "allowImportingTsExtensions": true,
    "resolveJsonModule": true,
    "isolatedModules": true,
    "noEmit": true,
    "jsx": "react-jsx",
    "allowJs": true,
    "checkJs": false,
    "strict": false,
    "baseUrl": ".",
    "paths": { "@/*": ["./src/*"] }
  },
  "include": ["src"],
  "references": [{ "path": "./tsconfig.node.json" }]
}
"#;

pub const TSCONFIG_NODE_JSON: &str = r#"{
  "compilerOptions": {
    "composite": true,
    "skipLibCheck": true,
    "module": "ESNext",
    "moduleResolution": "bundler",
    "allowSyntheticDefaultImports": true,
    "strict": false
  },
  "include": ["vite.config.ts"]
}
"#;

pub const VERCEL_JSON: &str = r#"{
  "$schema": "https://openapi.vercel.sh/vercel.json",
  "buildCommand": "npm run build",
  "outputDirectory": "dist",
  "framework": "vite",
  "rewrites": [{ "source": "/(.*)", "destination": "/" }]
}
"#;

pub const GITIGNORE: &str = r#"# Dependencies
node_modules

# Build output
dist
dist-ssr

# Local env files (never commit secrets)
.env
.env.local
.env.*.local

# Logs
*.log
npm-debug.log*
yarn-debug.log*
yarn-error.log*

# Editor / OS
.DS_Store
.vscode
.idea
"#;

pub const ENV_EXAMPLE: &str = r#"# Example environment variables for this static site.
# Copy to ".env" and fill in. Only variables prefixed with VITE_ are exposed
# to the browser bundle. NEVER put private/secret keys here -- anything in a
# VITE_ variable is publicly visible in the built site.

# VITE_PUBLIC_API_BASE=https://api.example.com
# VITE_SUPABASE_URL=https://your-project.supabase.co
# VITE_SUPABASE_ANON_KEY=your-public-anon-key
"#;

pub const FAVICON_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect width="64" height="64" rx="14" fill="#0f172a"/>
  <text x="50%" y="56%" text-anchor="middle" dominant-baseline="middle"
        font-family="sans-serif" font-size="34" fill="#ffffff">S</text>
</svg>
"##;

pub fn deploy_md(site_name: &str) -> String {
    format!(
        r#"# Deploying {site_name}

This is a plain **Vite + React + Tailwind** site. It builds to static files in
the `dist/` folder, so you can host it for free almost anywhere.

## 1. Run it on your computer (optional)

You need [Node.js](https://nodejs.org) (LTS is fine). Then:

```bash
npm install     # download dependencies (one time)
npm run dev     # preview locally at http://localhost:5173
```

## 2. Build the production files

```bash
npm run build   # outputs the finished site into ./dist
npm run preview # preview the built site locally
```

## 3. Put it online (free options)

### Vercel (recommended, free tier)
1. Push this folder to a GitHub repository.
2. Go to <https://vercel.com>, click **Add New -> Project**, and import the repo.
3. Vercel auto-detects Vite. Click **Deploy**. Done.

A `vercel.json` is already included so client-side routes work.

### Netlify (free tier)
1. Push to GitHub.
2. On <https://netlify.com>, **Add new site -> Import an existing project**.
3. Build command: `npm run build`  -  Publish directory: `dist`.

### GitHub Pages (free)
1. `npm run build`.
2. Publish the contents of `dist/` to the `gh-pages` branch (e.g. with the
   `gh-pages` npm package) or via a GitHub Actions workflow.

## Editing your content

You do **not** need to touch the React code to change text, prices, links or
images. Everything editable lives in:

- `src/data/content.js`  - site name, navigation, hero text, footer.
- `src/data/products.js` - product / menu items (name, price, image, ...).
- `public/images/`       - drop your real images here (keep the file names).

## Secrets

Never commit real secret keys. Only `VITE_`-prefixed values in `.env` are sent
to the browser, and those are publicly visible. Use public/anon keys only.
"#
    )
}

/// SVG placeholder used for missing `.svg` references (shows the file name).
pub fn placeholder_svg(label: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="800" viewBox="0 0 1200 800">
  <rect width="1200" height="800" fill="#e2e8f0"/>
  <rect x="20" y="20" width="1160" height="760" fill="none" stroke="#94a3b8" stroke-width="4" stroke-dasharray="16 12"/>
  <text x="600" y="380" text-anchor="middle" font-family="sans-serif" font-size="48" fill="#475569">Missing image</text>
  <text x="600" y="450" text-anchor="middle" font-family="sans-serif" font-size="32" fill="#64748b">{label}</text>
</svg>
"##
    )
}
