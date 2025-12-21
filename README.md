# Telraam (Digit Solver)

Modern reimplementation of the classic `Telraam.exe` solver for the generalized “four fours” / digit-expression problem.

Given **3 or 4 input digits** (e.g. `1,7,8,9`) and a range (default **0–200**), the program searches for the **simplest** expression for every whole number in the range, using **only those digits** plus the enabled operations.

## Status

The project has a working solver, CLI, and a basic desktop UI:

- Solver: `+ − × ÷`, parentheses, concatenation, digit order (Volgorde), and bounded “all solutions”
- Binary ops: optional `^` and `root(n,x)` (exact-only, with safety limits; see `docs/decisions.md`)
- Unary ops: `sqrt(x)`, `cbrt(x)`, `sqr(x)`, `cube(x)`, `inv(x)`, `x%`, `!n` (subfactorial), `gamma(n)`, `x!`, `x!!`, `.digits`, `.digitsr`, `.(digits)r` (exact-only) with separate “start digits” vs “after binary” limits
- Desktop UI: Solve + Settings tabs, cancel + preview, status panel (found/smallest missing/last found), continuation list (next missing targets), keyboard-friendly copy/select, optional expression-count instrumentation, settings persistence, save-to-file

See `TODO.md` for what’s next (more unary ops like subfactorial/gamma, performance work, releases).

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

Search budgets (optional; may produce incomplete results):

```bash
# Stop after a wall-clock budget (milliseconds)
cargo run -p telraam-cli -- --digits 1,7,8,9 --min 0 --max 200 --time-limit-ms 250

# Stop after exploring a bounded search space
cargo run -p telraam-cli -- --digits 1,7,8,9 --min 0 --max 200 --max-candidates-generated 500000 --max-states-visited 1000
```

Disk cache (best-only; skipped when budgets are enabled):

```bash
cargo run -p telraam-cli -- --digits 1,7,8,9 --min 0 --max 200 --cache true
```

Allow “drop one digit” (expert mode):

```bash
# If 4 digits are provided, also try all 3-digit subsets and pick the best per-target result.
cargo run -p telraam-cli -- --digits 2,0,2,5 --use drop-one --min 0 --max 200
```

Enable `^` and `root`:

```bash
cargo run -p telraam-cli -- --digits 1,7,8,9 --min 0 --max 200 --pow true --root true
```

Optional (puzzle variant): treat `0^0` as `1`:

```bash
cargo run -p telraam-cli -- --digits 2,0,2,6 --min 1 --max 100 --pow true --pow-zero-zero-is-one true
```

Enable `sqrt(x)` (exact-only):

```bash
# Apply sqrt() to digit literals/concats (up to 1 level)
cargo run -p telraam-cli -- --digits 4,4,4 --min 0 --max 50 --sqrt-start-depth 1

# Apply sqrt() after binary ops (up to 2 levels)
cargo run -p telraam-cli -- --digits 4,4,4 --min 0 --max 50 --sqrt-after-depth 2
```

Enable factorial:

```bash
# Apply factorial to digit literals/concats (and optionally allow factorial-of-factorial via depth 2)
cargo run -p telraam-cli -- --digits 4,4,4 --min 0 --max 50 --fact-start-depth 1
cargo run -p telraam-cli -- --digits 3,3,3 --min 0 --max 800 --fact-start-depth 2

# Apply factorial after binary ops
cargo run -p telraam-cli -- --digits 2,2,2,2 --min 0 --max 200 --fact-after-depth 1

# Double factorial (x!!)
cargo run -p telraam-cli -- --digits 4,4,4 --min 0 --max 50 --double-fact-start true
```

Enable square:

```bash
# Apply sqr(x) to digit literals / concatenations
cargo run -p telraam-cli -- --digits 1,2,3,4 --min 0 --max 200 --sqr-start true

# Apply sqr(x) after binary ops
cargo run -p telraam-cli -- --digits 1,2,3,4 --min 0 --max 200 --sqr-after true
```

Enable cube:

```bash
# Apply cube(x) to digit literals / concatenations
cargo run -p telraam-cli -- --digits 1,2,3,4 --min 0 --max 200 --cube-start true

# Apply cube(x) after binary ops
cargo run -p telraam-cli -- --digits 1,2,3,4 --min 0 --max 200 --cube-after true
```

Enable cube root / reciprocal / percent:

```bash
# Cube root (exact-only)
cargo run -p telraam-cli -- --digits 3,4,3 --min 0 --max 50 --cbrt-start true

# Reciprocal (exact-only inverse)
cargo run -p telraam-cli -- --digits 3,3,3 --min 0 --max 50 --inv-start true

# Percent (x% = x/100)
cargo run -p telraam-cli -- --digits 5,0,2 --min 0 --max 50 --pct-start true
```

Enable subfactorial / gamma:

```bash
# Subfactorial (!n) / derangements (integer-only)
cargo run -p telraam-cli -- --digits 4,4,4 --min 0 --max 50 --subfact-start true

# Gamma (gamma(n) = (n-1)!) (integer-only)
cargo run -p telraam-cli -- --digits 4,4,4 --min 0 --max 50 --gamma-start true
```

Enable decimals / repeating decimals:

```bash
# Finite decimals like `.8` / `.19`
cargo run -p telraam-cli -- --digits 1,7,8,9 --min 0 --max 200 --dec-start true

# Repeating decimals, tail-repeat form like `.7r` / `.19r` (max pattern length 2 here)
cargo run -p telraam-cli -- --digits 1,7,8,9 --min 0 --max 200 --repeat-start-max-len 2

# Repeating decimals, block-repeat form like `.(18)r` / `.(189)r` (max pattern length 3 here)
cargo run -p telraam-cli -- --digits 1,7,8,9 --min 0 --max 200 --repeat-block-max-len 3
```

Rules of the Year Game (2026) — suggested flags:

```bash
# Digits: 2,0,2,6. Targets: 1..100. Allowed ops: + - * / sqrt ^ ! !!, concatenation, decimals.
# Disallowed: root(n,x), sqr/cube/cbrt/inv/%/subfact/gamma, repeating decimals, factorial-of-factorial.
cargo run -p telraam-cli -- --digits 2,0,2,6 --min 1 --max 100 --pow true --pow-zero-zero-is-one true --sqrt-start-depth 1 --sqrt-after-depth 1 --fact-start-depth 1 --fact-after-depth 1 --double-fact-start true --double-fact-after true --dec-start true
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

In the desktop app, the Settings tab includes an “Apply Year Game 2026 preset” button that
configures the solver for the 2026 rules (digits `2,0,2,6`, range `1..100`, allowed ops, etc.).

On Linux you may need system dependencies (webkit2gtk, librsvg). See `apps/desktop/README.md`.

## Decisions

Solver semantics, “simplicity” scoring, and UI/stack decisions live in `docs/decisions.md`.

## Documentation

- `docs/how-it-works.md` — solver architecture (DP, scoring, pruning, determinism)
- `docs/operations.md` — operation reference (domains, caps, rendering)
- `docs/examples.md` — CLI examples + pointers to fixtures
- `docs/releasing.md` — how to cut a release (tags + CI artifacts)

## Security

See `SECURITY.md`.

## Releases

- `CHANGELOG.md` tracks notable changes.
- GitHub Actions `release.yml` builds CLI + desktop bundles for Windows/macOS/Linux on `v*` tags (draft release) and on manual dispatch.
