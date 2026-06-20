# SiteSmith

**SiteSmith** is a small, free, cross-platform **desktop app** that turns a
**Lovable / GitHub export ZIP** into a clean, editable, free-to-deploy
**static Vite + React + Tailwind** site — automatically.

Drop in a ZIP, and SiteSmith will:

1. **Unzip & analyze** the project (detects Vite/React, Next, TanStack Start, Remix, …).
2. **Convert it to a plain static Vite + React + Tailwind** project (`index.html` +
   `src/main.tsx` + `src/App.tsx`), keeping it visually faithful.
3. **Externalize editable content** into `src/data/content.js` and
   `src/data/products.js`, and collect images into `public/images/`.
4. **Scan for missing images** — anything the code references but that wasn't in the
   ZIP — and generate a **ready-to-paste prompt for Lovable** so it commits the real
   files to GitHub. The converted site still builds, using clearly-marked placeholders.
5. Let you **download the converted ZIP** or **open the output folder**, and optionally
   **verify the build** with your local Node/npm.

> No paid services. No secrets are ever written into the app bundle or the generated
> output. Your files stay on your computer (the only optional network use is downloading
> remote images you opted in to).

---

## Download & install

Grab the installer for your platform from the
[**Releases**](https://github.com/ldmedia05-cyber/ConvoApp/releases) page:

| Platform | File |
|---|---|
| Windows  | `SiteSmith_x.y.z_x64-setup.exe` or `.msi` |
| macOS    | `SiteSmith_x.y.z_*.dmg` (Apple Silicon & Intel) |
| Linux    | `site-smith_x.y.z_amd64.AppImage` (also `.deb`) |

> macOS/Windows builds are unsigned by default. On macOS, right-click → **Open** the first
> time; on Windows, choose **More info → Run anyway** on the SmartScreen prompt. See
> [Code signing](#code-signing--auto-updates-optional) to remove these prompts.

### The Node requirement (optional)

SiteSmith does the entire conversion on its own. The only feature that needs
[**Node.js**](https://nodejs.org) installed is the optional **"Verify build"** step,
which runs `npm install && npm run build` against the converted project to confirm it
compiles. If Node isn't found, the rest of the app works exactly the same — the converted
project is still ready to `npm install && npm run build` yourself or deploy to Vercel/Netlify.

---

## How to use

1. On Lovable, connect your project to GitHub, then **download the repo as a ZIP** from GitHub.
2. Open **SiteSmith** and **drag-drop the ZIP** onto the drop zone (or click to browse).
3. Watch the progress: **Analyze → Convert → Externalize → Scan images → (Verify)**.
4. On the results screen:
   - Copy the **Lovable prompt** for any missing images (one click).
   - **Download converted ZIP** or **Open output folder**.
5. Deploy the output for free — see `DEPLOY.md` inside the converted project.

### Editing your converted site (no coding)

Everything editable lives in a few obvious places:

- `src/data/content.js` — site name, navigation, hero text, links, footer.
- `src/data/products.js` — product/menu items (name, description, price, image).
- `public/images/` — drop real images here (keep the filenames).

---

## The headline feature: missing images → a Lovable prompt

Lovable often references images that are **generated/hosted** and therefore **not present**
in a GitHub export. SiteSmith finds every image reference — ES `import`s, `<img src>`,
CSS `url(...)`, `/images/...` public paths, and string paths in `src/data/*` — and classifies each:

- **Present** in the ZIP → copied into `public/images/`.
- **Remote URL** → optionally downloaded locally; if unreachable, flagged as missing.
- **Missing** → a placeholder is generated so the site still builds, and the file is listed.

For everything missing, SiteSmith writes `MISSING_IMAGES.md` and produces a copy-paste prompt:

> Please add the following image files to the GitHub repo under `public/images/` and commit
> them so they're included in the next export. Keep the exact filenames listed below…
> `public/images/hero-espresso.jpg` — hero / banner section, …

Paste it into Lovable, let it commit the files, export a fresh ZIP, and run SiteSmith again —
the placeholders are replaced with your real images.

---

## Project structure

```
.
├─ src/                     # Desktop UI (React + TS + Tailwind, runs in the Tauri webview)
│  ├─ components/           #   DropZone, ProgressView, Results, shadcn-style ui/*
│  ├─ lib/                  #   api.ts (Tauri invoke wrappers), utils.ts
│  └─ types.ts              #   TS mirror of the Rust report model
├─ src-tauri/               # Tauri v2 native shell (Rust)
│  ├─ src/lib.rs            #   commands: convert_zip, verify_output, export_zip, open_path, …
│  ├─ tauri.conf.json
│  └─ capabilities/
├─ crates/
│  └─ sitesmith-core/       # The conversion engine (pure Rust, fully tested, no Tauri deps)
│     ├─ src/               #   extract, analyze, scaffold, content, images, prompt, pack, verify
│     ├─ src/bin/sitesmith.rs  # headless CLI
│     └─ tests/             #   unit + integration tests with a Lovable-style fixture
├─ .github/workflows/       # ci.yml (tests/build) + release.yml (installers → GitHub Releases)
└─ app-icon.png             # icon source (regenerate the set with `npm run icons`)
```

The conversion logic lives in **`sitesmith-core`** with **no desktop dependencies**, so it is
unit-tested in CI and usable as a CLI without a GUI.

---

## Build from source

### Prerequisites
- [Node.js](https://nodejs.org) 18+ and npm
- [Rust](https://rustup.rs) (stable)
- Tauri's OS prerequisites: <https://v2.tauri.app/start/prerequisites/>
  (Linux needs `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `librsvg2-dev`, `patchelf`, …)

### Run the desktop app in dev
```bash
npm install
npm run tauri dev
```

### Build installers locally
```bash
npm run tauri build
# installers land in src-tauri/target/release/bundle/
```

### Use the headless conversion engine (no GUI needed)
```bash
# build the CLI
cargo build -p sitesmith-core --release

# convert a ZIP (or an already-extracted folder)
./target/release/sitesmith convert ./export.zip --out ./converted

# also write a ZIP, and verify the output builds
./target/release/sitesmith convert ./export.zip --out ./converted --zip ./site.zip --verify

# machine-readable report
./target/release/sitesmith convert ./export.zip --out ./converted --json
```

### Run the tests
```bash
cargo test -p sitesmith-core   # engine unit + integration tests
npm run typecheck && npm run build   # desktop UI
```

---

## Releasing (GitHub Releases, free)

Pushing a tag builds installers for Windows, macOS (Intel + Apple Silicon) and Linux and
publishes them to a **draft GitHub Release**:

```bash
git tag v0.1.0
git push origin v0.1.0
```

The matrix build is defined in [`.github/workflows/release.yml`](.github/workflows/release.yml)
using `tauri-apps/tauri-action`. Review the draft release, then publish it.

### Code signing & auto-updates (optional)

- The Tauri **updater** plugin is wired in behind the `updater` cargo feature. To enable it,
  generate a signing key (`npm run tauri signer generate`), add the **public key** to
  `tauri.conf.json` (`plugins.updater`), build with `--features updater`, and set
  `TAURI_SIGNING_PRIVATE_KEY` / `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` as repo secrets (used by the
  release workflow). **Never commit private keys.**
- Without signing keys, installers are produced unsigned and the updater stays off — everything
  else works.

---

## Limitations & notes

- **Best for the Lovable happy path** (Vite + React + TypeScript + Tailwind), which converts
  cleanly. **Next.js / TanStack Start / Remix** projects get a best-effort static Vite build;
  server-only features (API routes, server components, loaders) are not ported and are flagged
  for you to re-wire.
- Content externalization seeds `content.js` / `products.js` with detected data and a clear,
  editable structure; deeply custom layouts may need a little manual tidying.
- The converted build uses `vite build` (esbuild) so it succeeds even with loose types; run
  `tsc` yourself if you want strict type-checking.
- **Security:** generated clients may only use **public/anon keys** and `VITE_`-prefixed env
  vars (which are publicly visible in any static build). SiteSmith never writes secrets.

## License

MIT
