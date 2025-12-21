# Telraam (Digit Solver)

Modern reimplementation of the classic `Telraam.exe` solver for the generalized “four fours” / digit-expression problem.

Given **3 or 4 input digits** (e.g. `1,7,8,9`) and a range (default **0–200**), the program searches for the **simplest** expression for every whole number in the range, using **only those digits** plus the enabled operations.

## Status

The project has a working solver, CLI, and a basic desktop UI:

- Solver: `+ − × ÷`, parentheses, concatenation, digit order (Volgorde), and bounded “all solutions”
- Binary ops: optional `^` and `root(n,x)` (exact-only, with safety limits; see `docs/decisions.md`)
- Desktop UI: Solve + Settings tabs, settings persistence, save-to-file

See `TODO.md` for what’s next (unary ops, cancellation/preview, performance work, releases).

## Legacy reference

- `telraam_input.png` and `telraam_settings.png` show the original UI we’re recreating.
- `1-7-8-9#1.txt` is example output (digits `1-7-8-9`, targets up to 200).
- `Telraam.exe` is included only as a historical reference.

## Repository layout

- `crates/solver` — Rust library: solver core (no UI dependencies)
- `crates/cli` — Rust CLI wrapper around the solver core
- `apps/desktop` — Tauri desktop app (UI)
- `docs/` — design notes and decisions
- `fixtures/` — regression fixtures and golden outputs (later)

## Quickstart (CLI)

Best-only results:

```bash
cargo run -p telraam-cli -- --digits 1,7,8,9 --min 0 --max 200
```

Enable `^` and `root`:

```bash
cargo run -p telraam-cli -- --digits 1,7,8,9 --min 0 --max 200 --pow true --root true
```

All-solutions (bounded per target):

```bash
cargo run -p telraam-cli -- --digits 1,7,8,9 --min 0 --max 200 --all true --max-per-target 25
```

## Desktop UI

```bash
cd apps/desktop
npm install
npm run tauri dev
```

On Linux you may need system dependencies (webkit2gtk, librsvg). See `apps/desktop/README.md`.

## Decisions

Solver semantics, “simplicity” scoring, and UI/stack decisions live in `docs/decisions.md`.
