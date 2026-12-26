# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this directory.

This directory is the website of [aictl](https://github.com/pwittchen/aictl), deployed at https://aictl.app. The parent repo's `CLAUDE.md` (one level up) covers the Rust code itself — this file covers only the website.

## Commands

```bash
bun install
bun run dev       # dev server on http://localhost:3000 (serve.ts)
bun run build     # minified output to ./dist (build.ts)
bun run clean     # rm -rf dist
```

There is no test suite, no linter, and no framework. Bun is the only toolchain.

## Pages

- `index.html` — the landing page. Keep it minimal: what aictl is, a preview, a handful of features, downloads, contact. No config keys, flags or API detail here; those go to the docs.
- `docs.html` — all the documentation, served at `/docs/`. One page in three parts, `#desktop`, `#terminal` and `#server`; `docs.js` shows one at a time and picks it from the hash. Section ids carry their part as a prefix (`terminal-hooks`). A new section needs an entry in the contents sidebar. Without JS all three parts follow each other.
- `privacy.html`, `404.html` — text pages in `.page`. `404.html` is `noindex`.
- `redirect.html` — `build.ts` writes it out as `terminal.html`, `server.html` and `desktop.html`, the pages the docs replaced. It maps old deep links (`/terminal.html#hooks`) to the new ids, so don't rename docs sections without checking it.

All links to local files are root-absolute, because the docs live in a folder and the 404 page is served from any path.

## Code

- `style.css` holds the tokens and everything shared; `docs.css` only the docs layout.
- Code blocks in the docs are `<pre class="code" data-lang="…"><code>` with plain text; `docs.js` adds colors and the copy button. `sh` is a single command (shown with a prompt), `script` a longer shell snippet, `json` and `toml` are themselves.
- `theme.js` is the system / light / dark switch. Each page repeats a small inline script in `<head>` that applies the saved choice before first paint.
- `actions.js` reports the DataFast goals: `copy_install_<cli|server|desktop>` for elements with `data-install` (and `data-install-method`), `download_desktop_macos` for links with `data-arch`.
- `build.ts` copies `../install.sh` to `dist/install.sh` and `../install-server.sh` to `dist/server/install.sh`, only for already released versions whose `--update` still downloads them from the site. The one-line installers on the site, in the docs and in the app use the scripts on GitHub (`https://raw.githubusercontent.com/pwittchen/aictl/master/install.sh` and `install-server.sh`), so that they don't depend on the domain. Don't move or rename either script: released versions update through those URLs. The Homebrew commands on the site install from [pwittchen/homebrew-tap](https://github.com/pwittchen/homebrew-tap). Add a new page to `PAGES` there and to `sitemap.xml`.
- Don't put the app version on the site: releases neither update nor deploy it. Link to the releases page instead.

`dist/` is the deploy artifact — any static host works.

## Design

Follow [`docs/DESIGN.md`](../docs/DESIGN.md), which the site shares with the desktop app and with the sites of nox, nodio, kayet, zora and horin. No frameworks, no dependencies beyond `bun-types`.
