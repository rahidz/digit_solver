# Telraam (Digit Solver)

Modern reimplementation of the classic `Telraam.exe` solver for the generalized “four fours” / digit-expression problem.

Given **3 or 4 input digits** (e.g. `1,7,8,9`) and a range (default **0–200**), the program searches for the **simplest** expression for every whole number in the range, using **only those digits** plus the enabled operations.

## Status

Milestone 0 (scaffolding + spec decisions) is complete. Next up is **Milestone 1** (MVP solver). See `TODO.md`.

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

## Quickstart (CLI placeholder)

The CLI runs the MVP solver (+ − × ÷, parentheses, concatenation).

```bash
cargo run -p telraam-cli -- --help
```

## Decisions

Solver semantics, “simplicity” scoring, and UI/stack decisions live in `docs/decisions.md`.
