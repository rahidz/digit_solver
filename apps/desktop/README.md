# Telraam Desktop (Tauri)

Desktop UI for Telraam (Digit Solver), built with **Tauri 2** + **React/TypeScript**.

This app calls the Rust solver in `crates/solver` via Tauri commands.

## Dev setup

From repo root:

```bash
cd apps/desktop
npm install
npm run tauri dev
```

## Linux prerequisites

On Linux, Tauri typically needs system libraries such as **webkit2gtk** and **librsvg**.

If `npm run tauri dev` fails with missing dependency errors, install the prerequisites listed in the official guide:

- https://tauri.app/start/prerequisites/

## What’s implemented (MVP)

- Solve tab: digits + range → run solver (best mode streams progress + supports cancel) → show results table
- Settings tab: basic operation toggles, unary sqrt/factorial/square/cube/decimal controls, concatenation, order (Volgorde), and K-per-value
- Save / preview output to a text file (defaults to `digits#run.txt` and `digits#PRErun.txt`)
