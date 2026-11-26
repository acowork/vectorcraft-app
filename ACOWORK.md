# ACowork hosted adaptation

This repository is the **ACowork fork** of [storytold/vectorcraft](https://github.com/storytold/vectorcraft).

Goal: ship a supervised hosted app (ADR-116) that Desktop can install via the
[ACoworkAppGallery](https://github.com/acowork/ACoworkAppGallery) entry
`apps/acowork/vectorcraft` and open inside an iframe.

## Name and marks

The hosted app **id** stays `vectorcraft`. The public name is **VectorCraft (ACowork)**
so it is not presented as an ArtCraft product.

- You may say, in plain text, that this work is based on VectorCraft by the ArtCraft team.
- Do **not** ship or display the ArtCraft name, wordmark or logos (`docs/brand/` is not open source; see upstream `docs/brand/LICENSE-brand.txt`).
- The VectorCraft **app icon** (`assets/app-icon/`) is original VectorCraft artwork under MIT OR Apache-2.0. That is what the package and gallery use — not the ArtCraft mark.
- Homepage for this adaptation is this fork. Upstream stays `https://github.com/storytold/vectorcraft`.
- Every `.app` tree copies `LICENSE-MIT`, `LICENSE-APACHE`, `packaging/acowork/NOTICE`, and `assets/ICON-LICENSE.txt`.

## Layout

| Path | Role |
|---|---|
| [`apps/vectorcraft-acowork`](apps/vectorcraft-acowork) | Loopback host binary: `/health`, `/ui/*`, `POST /mcp` |
| [`packaging/acowork`](packaging/acowork) | `app.toml` + stage scripts for an unsigned `.app` tree |
| [`apps/vectorcraft-web`](apps/vectorcraft-web) | Upstream Trunk/WASM UI (copied into package `ui/` when ready) |

- Visual canvas: workspace `*.vectorcraft` (and related extensions) + `open_file` / `save_file`.

## In-iframe bridge (ADR-118 / design doc 35)

ACowork opens this app in a sandboxed iframe (no `allow-same-origin`) and injects a small
script into `/ui/` ([`apps/vectorcraft-acowork/src/ui.rs`](apps/vectorcraft-acowork/src/ui.rs)). It:

- uses the page API rather than a host mode (`craft-web-host` is not a dependency here):
  the file arrives through `window.vectorcraft.openFile(name, bytes)`;
- pushes no theme — this app has no UI light theme, the drawing's own colours are the subject;
- follows the shell's language: ACowork names it in the entry URL (`?lang=`, which
  `detect_language` already reads), and a `locale` message applied while the app is open maps the
  shell's tag to a code `Lang::from_code` accepts (`zh-CN` → `zh-hans`, `zh-TW` → `zh-hant`) before
  running `app.language` — the command takes the app's own codes, not a BCP 47 tag;
- forwards saves by watching the page API's saved-file list (`captureDownloads`), which has no
  save event of its own.

Workspace extensions this build claims (`packaging/acowork/app.toml`
`[ui.canvas] extensions`): `vectorcraft`, `drawcraft`, `vctemplate`, `svg`, `svgz`, `ai`, `ait`, `eps`, `epsf`, `dxf`, `cdr`, `cdt`, `emf`, `wmf`, `plt`, `hpgl`. Installing the app takes those formats over from the
built-in viewers; uninstalling gives them back.

## Build a package tree (Windows)

```powershell
# Placeholder UI (fast) — enough to exercise install + iframe shell
.\packaging\acowork\package.ps1

# Real web UI built from this tree (needs trunk + wasm32 target)
.\packaging\acowork\package.ps1 -WithWebUi
```

Then, from the ACowork monorepo (or a release of `acowork-pack-app`):

```text
acowork-pack-app --app-dir <staged-dir> --output vectorcraft-<ver>-windows-x86_64.app
# optional: sign with acowork-sign, publish GitHub Release, set gallery package.url + sha256
```

Until a signed Release exists, Gallery `package` stays `null`. Unsigned installs need
`apps.allow_unsigned = true` or `dev_mode`.
