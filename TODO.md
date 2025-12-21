# Telraam (Digit Solver) — TODO

Rebuild the classic `Telraam.exe` into a modern, maintainable solver + UI for the generalized “four fours” / digit-expression problem.

**Goal:** for a chosen set of **3 or 4 digits** (e.g. `1,7,8,9`) and a configurable target range (default **0–200**), find the **simplest** mathematical expression for every whole number in-range, using **only those digits** (no other numerals) plus allowed operations.

This TODO starts with an MVP solver that supports only `+ − × ÷` (and parentheses + concatenation), and ends with a polished, distributable desktop app (plus CLI) with a settings panel similar to the original Telraam UI (`telraam_input.png`, `telraam_settings.png`) and output comparable to `1-7-8-9#1.txt`.

---

## Milestone 0 — Project decisions + scaffolding (fast)

- [x] Pick a tech stack for:
  - [x] **Core solver** (Rust; see `docs/decisions.md`).
  - [x] **Desktop UI** (Tauri + modern web UI; see `docs/decisions.md`).
  - [x] **CLI** (Rust; thin wrapper over solver).
- [x] Define the project layout:
  - [x] `crates/solver` (library)
  - [x] `crates/cli` (command line tool)
  - [x] `apps/desktop` (UI placeholder)
  - [x] `docs/`
  - [x] `fixtures/`
- [x] Add base repo docs:
  - [x] `README.md`
  - [x] `LICENSE`
  - [x] `CONTRIBUTING.md` + issue templates
- [x] Add CI early:
  - [x] lint/format + unit tests on PRs
  - [x] release workflow placeholder (manual)

---

## Milestone 1 — MVP solver (4 ops + concatenation) ✅ “basic but functional”

**Target:** Given digits and max target (default 200), produce `n = expression` for each integer `n` in-range, using:

- binary: `+ − × ÷`
- grouping: parentheses (as needed)
- concatenation: e.g. `1` and `7` can form `17`
- **no unary ops yet**
- allow “use 3 digits” and “use 4 digits” modes (or “3 or 4” combined mode)

### 1.1 Problem spec + correctness rules

- [x] Decide and document “digit usage” rules (see `docs/decisions.md`).
- [x] Decide “order” rule (see `docs/decisions.md`).
- [x] Define concatenation behavior (see `docs/decisions.md`).
- [x] Define output formatting rules (ASCII MVP; minimal parentheses).

### 1.2 Expression representation + evaluation (exact arithmetic)

- [x] Implement an expression AST (digit literals + concatenations; binary `+ − × ÷`).
- [x] Track digit usage via subset/interval DP states (no extra digits introduced).
- [x] Compute a “cost” used for simplicity ranking (weighted op cost + length + stable tie-break).
- [x] Use **exact rationals** for evaluation in MVP (reduced fractions; safe zero-division handling).
- [x] Implement basic canonicalization to reduce duplicates (normalize commutative operand order in unordered mode).

### 1.3 Search algorithm (find simplest expression per value)

- [x] Implement DP enumeration:
  - [x] unordered mode: subset DP over digit masks
  - [x] ordered mode: interval DP that preserves digit order
  - [x] keep best K expressions per value per state
- [x] Add pruning controls:
  - [x] cap absolute numerator/denominator size
  - [x] cap expression cost / length (config-supported; CLI/UI wiring later)
  - [x] cap total retained expressions per state (config-supported; CLI/UI wiring later)
- [x] Collect best expressions for integer targets `0..max`.

### 1.4 “Simplicity” / scoring (critical)

Telraam’s “simplest” is subjective; we need a consistent definition.

- [x] Define a scoring function (documented in `docs/decisions.md`):
  - [x] primary: weighted op cost
  - [x] secondary: shorter rendered length (incl parentheses)
  - [x] final: lexicographic tie-break for determinism
- [x] Add deterministic tie-breaking (reproducible outputs + fixtures).

### 1.5 MVP CLI + example output

- [x] CLI command to run solver:
  - [x] input digits (`--digits 1,7,8,9`)
  - [x] `--min`, `--max` (default `0..200`)
  - [x] `--order true|false`
  - [x] `--concat true|false`
  - [x] `--output out.txt`
  - [x] `--use` modes (expert: optional “allow fewer digits”)
- [x] Output format (Telraam-inspired):
  - [x] header with settings + stats
  - [x] one best expression per integer; `?` if none
- [x] Add unit tests + a small golden fixture run (`fixtures/mvp_1-7-8-9_basic_0-20.txt`).

---

## Milestone 2 — Basic desktop UI (modern “Telraam”)

**Target:** replicate the *workflow* shown in `telraam_input.png` and `telraam_settings.png`, but with a modern, accessible UI.

### 2.1 Main window (like `telraam_input.png`)

- [x] Inputs:
  - [x] digit entry (3–4 fields + validation)
  - [x] range `From` / `To` (default `0..200`)
  - [x] run mode: best-only vs all-solutions (bounded; MVP)
- [x] Buttons:
  - [x] `Start`
  - [x] `Cancel` (stop computation gracefully; keep partial results)
  - [x] `Preview` (write a partial output file, like Telraam)
  - [x] `Close`
  - [x] `Clear`
- [x] Status widgets (match intent of Telraam):
  - [x] running log panel
  - [x] “Smallest missing” integer (like **Kleinste Niet Gev.**)
  - [x] “Count found” (like **Aantal Gevonden**)
  - [x] current target being solved + last-found expression

### 2.2 Settings tab (like `telraam_settings.png`)

- [x] Binary ops group:
  - [x] add/sub/mul/div toggles (MVP)
  - [x] exp/root toggles
  - [x] optional “Treat 0^0 as 1” toggle (for puzzle variants)
- [x] Concatenation group:
  - [x] enable/disable
  - [x] “first/last” enumeration order (placeholder; not implemented)
- [x] “Order” toggle (**Volgorde**) for digit order rule
- [x] Advanced ops sections present:
  - [x] unary-on-start-digits group (sqrt + factorial + double factorial)
  - [x] unary-after-binary group (sqrt + factorial + double factorial)
  - [x] “Show expression count” instrumentation checkbox (like **Toon Aantal Expressies**)
- [x] “Reset to defaults” button (like **Herstel Standaardinstellingen**)
- [x] Add a “Year Game 2026” preset button (rules-based config)
- [x] Persist settings:
  - [x] store last used digits / settings in localStorage (desktop app)

### 2.3 Background compute + cancellation

- [x] Run solver on a background thread/task (UI stays responsive)
- [x] Support cancellation token:
  - [x] stop work quickly
  - [x] keep best-so-far results
- [x] Preview writes a file at any point (0–100% progress)

---

## Milestone 3 — Match Telraam-style output & “all solutions” mode

The example `1-7-8-9#1.txt` includes:

1) a header describing enabled operations, concatenation, and order,  
2) a best-expression list up to 200,  
3) a separator, then  
4) a full list of *all solutions per number* (when “Alle Oplossingen” is enabled).

- [x] Implement “All solutions” mode:
  - [x] generate multiple expressions per target
  - [x] deduplicate equivalent expressions (rendered + commutative normalization)
  - [x] allow a cap per target (to avoid massive files)
- [x] Implement file naming conventions:
  - [x] default: `digits#run.txt` (e.g. `1-7-8-9#1.txt`)
  - [x] preview: `digits#PRErun.txt` (e.g. `1-7-8-9#PRE1.txt`)
- [x] Ensure output is reproducible:
  - [x] stable sort order for “all solutions”
  - [x] include exact settings in header

---

## Milestone 4 — Extend binary operators (exp + root)

The original Telraam supports:
- binary: `^` (exponentiation), `root` (nth root)

- [x] Exponentiation `a ^ b`:
  - [x] define allowed domains (integer exponent; bounded magnitude; see `docs/decisions.md`)
  - [x] decide how to print (`a^b`)
  - [x] add overflow / magnitude caps (checked arithmetic + pruning)
  - [x] make `0^0` behavior configurable (default invalid; optional `0^0 = 1`)
- [x] Nth root `root(n, x)`:
  - [x] define semantics (`root(n,x) = x^(1/n)`)
  - [x] support exact results when they’re rational/integer; otherwise disallow (see `docs/decisions.md`)
- [x] Update scoring to avoid weird “cheats” dominating:
  - [x] treat `^` and `root` as higher cost than `+` (see `docs/decisions.md`)

---

## Milestone 5 — Extend unary operators (start-digits + after-binary)

Telraam splits unary ops into:

- **Unary, start numbers**: operations applied directly to digit-literals / concatenations (keeps search smaller)
- **Unary after binary**: operations applied to any sub-expression result

Implement unary operators in an incremental, testable way:

### 5.1 Square root family

- [x] `sqrt(x)`:
  - [x] exact handling for perfect squares / rationals (exact-only)
  - [x] safe handling for negative `x` (disallow)
- [x] repeated roots (configurable nesting depth up to 3):
  - [x] `sqrt(sqrt(x))`
  - [x] `sqrt(sqrt(sqrt(x)))`
- [x] Decide representation for non-rational intermediate values:
  - [x] v0.3: keep exact rationals only (do not generate `sqrt(2)` yet)
  - [ ] v0.4+: algebraic-number type (preferred long-term)
  - [ ] fallback: high-precision numeric with “prove integer” checks

### 5.2 Factorial family

- [x] `x!` (factorial):
  - [x] domain: non-negative integers only
  - [x] cap input size (avoid explosion): `x <= 20`
- [x] `x!!` (double factorial):
  - [x] domain: non-negative integers only
  - [x] cap input size: `x <= 20`
- [x] “factorial-of-factorial” (Telraam checkbox **Fac(Fac)**):
  - [x] define meaning: apply factorial twice (`(x!)!`), not `x!!`
  - [x] implement + align UI labels (separate from double factorial)

### 5.3 Decimal point + repeating decimals (overline)

Based on examples like `.1r`, `.19r`, `.(189)r`, and `.8`:

- [x] Decimal construction:
  - [x] allow turning an integer literal into a decimal literal (e.g. `8` → `.8`)
  - [x] decide rule for decimal placement: **leading decimals only** (`.19`, not `1.9`) in v0.4
  - [x] represent decimals exactly as rationals when finite
- [x] Repeating decimals / overline:
  - [x] `.xr` means `0.\overline{x}` (e.g. `.7r = 7/9`)
  - [x] `.xxr` means `0.x\overline{x}` (last digit repeats; e.g. `.19r = 0.1\overline{9} = 0.2`)
  - [x] `.(xx)r` means `0.\overline{xx}` (whole block repeats; e.g. `.(18)r = 18/99`)
  - [x] convert repeat patterns into exact fractions
- [x] Ensure formatting does not introduce forbidden digits:
  - [x] render as `.digits` / `.digitsr` / `.(digits)r` (no `0.` prefix)

### 5.4 Square / cube / reciprocal / percent / gamma / subfactorial (later)

Implement these only after the solver is stable and scoring is well-defined:

- [x] Square `sqr(x)` (Telraam uses `kw(x)` in Dutch output)
  - [x] print as `sqr(x)` (file/CLI/UI for now; `x²` could be a future rendering option)
- [x] Cube `cube(x)`
- [x] Cube root `cbrt(x)` (exact-only, like `sqrt` / `root`)
- [x] Reciprocal `inv(x)` (print as `inv(x)`; avoid `1/x` in output)
- [x] Percent `x%` (treat as `x/100`, but do not print `/100`)
- [x] Subfactorial `!n` (derangements)
- [x] Gamma `gamma(n)` (integer-only; `gamma(n) = (n−1)!` for positive integers)

---

## Milestone 6 — Performance, pruning, and solver “quality”

As operations grow, brute-force explodes. Invest in solver engineering:

- [x] Add solver-level “search budgets” (best-effort early stop; results may be incomplete):
  - [x] max candidates generated
  - [x] max DP states visited
  - [x] time limit (ms)
- [x] Expose budgets in the CLI:
  - [x] `--max-candidates-generated`
  - [x] `--max-states-visited`
  - [x] `--time-limit-ms`
  - [x] report `elapsed_ms` + `stopped_early` in output header
- [x] Expose budgets in the desktop UI (Settings tab)
- [x] Per-target cap for all-solutions
- [ ] Improve deduplication:
  - [x] canonical forms for commutative/associative ops (+/*) in unordered mode
  - [x] simplify rationals (normalized/reduced fractions)
  - [x] avoid swapped duplicates when operands are identical (unordered mode)
  - [ ] simplify obvious identities (must not “drop” digits)
- [x] Add memoization layers:
  - [x] subset → computed results cache (unordered mode, duplicate digits)
  - [x] persistent cache keyed by digits + settings (desktop localStorage; best mode)
  - [x] disk cache keyed by digits + settings (optional; CLI)
- [ ] Parallelize:
  - [x] parallelize multi-digit-set runs (CLI drop-one)
  - [ ] per-subset / per-partition parallel combine
  - [ ] UI progress aggregation
- [x] Instrumentation (counters + timing):
  - [x] candidates generated/kept + states visited
  - [x] total elapsed time + stopped-early indicator
  - [x] timings per phase (seed/combine/prune breakdown)

---

## Milestone 7 — UX polish + parity with Telraam workflow

- [x] Better results browsing:
  - [x] table of `n` → expression
  - [x] filter: missing only, found only
  - [x] click to copy expression
- [x] “Continuation list” feature (Telraam: **Vervolglist**):
  - [x] define behavior (show next N missing targets)
  - [x] implement and document
- [x] Robust input validation:
  - [x] prevent forbidden digits in output
  - [x] handle duplicate digits cleanly (e.g., `4,4,4,4`)
- [x] Localization:
  - [x] English UI first, optional Dutch strings later
- [x] Accessibility:
  - [x] keyboard navigation for copy/select actions (Tab + Enter/Space)
  - [x] focus-visible styling for clickable rows/cells
  - [x] readable default font + high-contrast theme baseline

---

## Milestone 8 — Professional distribution on GitHub

- [ ] Create a clean release process:
  - [x] versioning + changelog
  - [ ] signed builds if feasible
  - [x] artifacts for Windows/macOS/Linux (CLI + desktop via GitHub Actions)
- [x] Add documentation:
  - [x] “How it works” solver overview
  - [x] operation reference (exact semantics + domain restrictions)
  - [x] example runs (include `1-7-8-9` reference outputs)
- [x] Add project hygiene:
  - [x] issue templates (bug/feature)
  - [x] security policy
  - [x] automated dependency updates (Dependabot)
- [x] Add regression fixtures:
  - [x] golden outputs for a few digit sets and settings
  - [x] CI compares outputs (or checksum) for stability

---

## Open questions (answer before v1.0)

- [x] What exact definition of “simplest” should we use (string length vs op count vs weighted ops)? (see `docs/decisions.md`)
- [x] Should “3-or-4 digits” pick the globally simplest expression even if it uses fewer digits? (see `docs/decisions.md`)
- [x] Should we allow unary ops on *any* intermediate result, or keep Telraam’s “start vs after-binary” split? (see `docs/decisions.md`)
- [x] How strict should we be about “no other digits” in printed output for ops like reciprocal and percent? (see `docs/decisions.md`)
- [x] How should digit order interact with concatenation when **Volgorde** is enabled? (see `docs/decisions.md`)
