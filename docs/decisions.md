# Decisions (Milestone 0)

This document locks down the key choices needed to start implementing Milestone 1 without constantly revisiting fundamentals.

If we later need to change something, we’ll update this file and treat it like a “design decision log”.

---

## Stack

### Core solver

- **Language:** Rust
- **Reason:** fast exhaustive search + strong typing, deterministic behavior, and easy cross-platform distribution.
- **Shape:** a standalone Rust library crate (`crates/solver`) with no UI dependencies.

### CLI

- **Language:** Rust
- **Reason:** distribution and testing convenience; also useful for regression fixtures and CI.

### Desktop UI

- **Framework:** Tauri (Rust backend) + modern web UI (TypeScript, likely React via Vite)
- **Reason:** native desktop distribution, modern UX, and ability to call the Rust solver directly.

---

## Repository layout

- `crates/solver` — solver core library
- `crates/cli` — CLI app
- `apps/desktop` — Tauri desktop app (React/TypeScript + Rust commands)
- `docs/` — specifications and design notes
- `fixtures/` — golden outputs and regression inputs

---

## Solver semantics (v0.1 target)

### Digit usage

- The user provides **either 3 digits or 4 digits**.
- **Default rule:** use **all provided digits exactly once** in each expression.
  - If the input contains duplicates (e.g. `4,4,4,4`), each occurrence must be used exactly once.
- Intermediate values may be negative and/or non-integers; final targets are whole numbers.

### “Volgorde” (digit order)

This matches the original Telraam **Volgorde** checkbox.

- **Volgorde = off (default):** digits are a multiset; any permutation may be used.
- **Volgorde = on:** digits must appear in the expression leaves **in the given left-to-right order**.
  - Concatenation is only allowed for **adjacent digits** in that order.
  - Equivalent view: partition the digit list into contiguous chunks (for concatenated literals), then insert binary operators between chunks with any parenthesization.

### Concatenation

- When enabled, adjacent digits can be concatenated into multi-digit literals (e.g. `1` and `7` → `17`).
- Concatenation never introduces new digits; it only changes tokenization.

### Binary advanced ops (v0.2 target)

For `^` and `root` we intentionally restrict domains to keep the search sane and results exact:

- Exponentiation `a ^ b`
  - `b` must evaluate to an **integer** (exact rational with denominator 1)
  - `|b| <= 12` (hard limit for now)
  - `0^0` is treated as **invalid** by default, but can be configured as `0^0 = 1`
    for puzzle variants that explicitly allow it (see `SolveConfig::pow_zero_zero_is_one`)
  - evaluation is exact (rational-to-integer exponent)
- Nth root `root(n, x)`
  - `n` must evaluate to an **integer** in the range `2..=12`
  - returns a value only when `x` is an **exact** perfect `n`th power as a rational (both numerator and denominator are perfect `n`th powers)
  - otherwise the operation is not applied

### Unary ops (v0.3 target)

We start with `sqrt(x)` because it’s common, useful, and fits nicely into our current exact-rational evaluator.

- `sqrt(x)`
  - **exact-only:** applied only when `x` is an exact rational perfect square, i.e. both numerator and denominator are perfect squares
  - negative `x` is **invalid** (no complex numbers in v0.3)
  - repeated application is allowed via nesting depth:
    - depth 1: `sqrt(x)`
    - depth 2: `sqrt(sqrt(x))`
    - depth 3: `sqrt(sqrt(sqrt(x)))`
- `cbrt(x)` (cube root)
  - **exact-only:** applied only when `x` is an exact rational perfect cube
  - negative `x` is allowed (`cbrt(-8) = -2`)
  - enabled via booleans (depth 1 only): `cbrt_start`, `cbrt_after`
- `x!` (factorial)
  - domain: **non-negative integers only**
  - hard cap: `x <= 20` (prevents runaway / overflow)
  - repeated application is allowed via nesting depth (this corresponds to Telraam’s **Fac(Fac)** checkbox):
    - depth 1: `x!`
    - depth 2: `(x!)!`
- `x!!` (double factorial)
  - domain: **non-negative integers only**
  - hard cap: `x <= 20`
  - definition: `n!! = n·(n-2)·(n-4)…`, with `0!! = 1` and `1!! = 1`
  - note: `x!!` is **not** the same as “factorial twice” (Fac(Fac)); we treat these as separate operations
- Subfactorial `!n` (derangements)
  - domain: non-negative integers only
  - hard cap: `n <= 20` (fits in `i64` and stays within solver pruning bounds)
  - enabled via booleans (depth 1 only): `subfact_start`, `subfact_after`
- Gamma `gamma(n)`
  - domain: positive integers only
  - definition: `gamma(n) = (n - 1)!` for integer `n > 0`
  - hard cap: `n <= 21` (since `(n-1)!` must stay within the factorial cap)
  - enabled via booleans (depth 1 only): `gamma_start`, `gamma_after`
- `inv(x)` (reciprocal / 1/x)
  - domain: any non-zero rational
  - definition: `inv(x) = 1/x` (exact reciprocal)
  - enabled via booleans (depth 1 only): `inv_start`, `inv_after`
- Percent `%`
  - domain: any rational
  - definition: `x% = x/100` (exact)
  - rendering: `x%` (do not print `/100` in output)
  - enabled via booleans (depth 1 only): `pct_start`, `pct_after`
- `sqr(x)` (square)
  - domain: any rational
  - definition: `sqr(x) = x·x` (exact rational multiplication)
  - valid for negative `x` as well (e.g. `sqr(-7) = 49`)
  - enabled via booleans (depth 1 only): `sqr_start`, `sqr_after`
- `cube(x)` (cube)
  - domain: any rational
  - definition: `cube(x) = x·x·x` (exact rational multiplication)
  - enabled via booleans (depth 1 only): `cube_start`, `cube_after`
- Decimal (start numbers only)
  - `.d1d2..dk` means `(d1d2..dk) / 10^k` (e.g. `.8 = 8/10`, `.19 = 19/100`)
  - this depends on the *digit string* (including leading zeros), not just the numeric value
  - enabled via `dec_start`
- Repeating decimals (start numbers only)
  - Tail-repeat form `.d1d2..dkr` means `0.d1d2..d(k-1)\overline{dk}`
    - examples: `.9r = 0.\overline{9} = 1`, `.19r = 0.1\overline{9} = 0.2`, `.79r = 0.7\overline{9} = 0.8`
    - enabled via `repeat_start_max_len` (max pattern length; `0` disables)
  - Block-repeat form `.(d1d2..dk)r` means `0.\overline{d1d2..dk} = (d1d2..dk) / (10^k - 1)`
    - example: `.(189)r = 189/999`
    - enabled via `repeat_block_max_len` (max pattern length; `0` disables)
- Telraam-style split:
  - **Unary start numbers:** apply to digit literals / concatenations
    - `sqrt_start_depth`, `fact_start_depth`, `double_fact_start`, `sqr_start`, `cube_start`, `cbrt_start`, `inv_start`, `pct_start`, `subfact_start`, `gamma_start`, `dec_start`, `repeat_start_max_len`, `repeat_block_max_len`
  - **Unary after binary:** apply to any binary-result expression
    - `sqrt_after_depth`, `fact_after_depth`, `double_fact_after`, `sqr_after`, `cube_after`, `cbrt_after`, `inv_after`, `pct_after`, `subfact_after`, `gamma_after`
- Non-rational intermediate values:
  - **not supported yet** (we do not introduce algebraic numbers in v0.3; `sqrt(2)` is simply not generated)

---

## “Simplicity” scoring (definition of “best”)

There is no single universal “simplest”, so we define a deterministic, explainable scoring function.

**Primary objective (default):**
1) minimize number of operations (binary + unary),
2) minimize total rendered length (after pretty-printing),
3) deterministic tie-break (stable).

We will treat different operators with different weights once advanced ops exist:

- `+` / `−` cheapest
- `×` / `÷` slightly more expensive
- `^` / `root` more expensive
- unary ops cost depends on “power” (`!` > `sqrt`, etc.)

This weighting will be configurable later, but the default must remain stable so fixtures don’t churn.

Current default weights:

- `+` / `−`: 1
- `×` / `÷`: 2
- `^`: 4
- `root`: 5
- `sqrt`: 3
- `cbrt`: 4
- `sqr`: 3
- `cube`: 4
- `inv`: 3
- `%` (percent): 4
- `!` (factorial): 6
- `!!` (double factorial): 7
- `!n` (subfactorial): 7
- `gamma`: 6
- `dec` (leading decimal point): 2
- `repeat` (repeating decimal): 3

---

## Answers to the open questions from `TODO.md`

### What exact definition of “simplest” should we use?

Use a **weighted cost** (operation count / op weights) as the main metric, with rendered-length as the secondary metric and stable tie-breaking as the last step.

Rationale: matches human intuition better than raw string length, and is robust once unary ops are added.

### Should “3-or-4 digits” pick the globally simplest expression even if it uses fewer digits?

We will **not** default to mixing digit counts in a single run.

- If the user enters 3 digits, the solver searches expressions using exactly those 3.
- If the user enters 4 digits, the solver searches expressions using exactly those 4.

Rationale: matches the original Telraam behavior and avoids trivial “drop a digit” solutions. We can add an explicit “allow fewer digits” expert option later if desired.

Note: the CLI now supports an explicit expert mode (`--use drop-one`) that will also try all 3-digit subsets when 4 digits are provided.

### Should we allow unary ops on any intermediate result?

Default behavior will follow Telraam’s split:

- unary-on-start-numbers (applied to digit-literals / concatenations)
- unary-after-binary (applied after combining subexpressions)

Rationale: keeps the search space manageable and matches the legacy UI’s mental model. An “expert mode” that allows unrestricted unary application can be added later behind a strong warning.

### How strict should we be about “no other digits” in printed output?

Very strict: **rendered expressions must not contain any numeral characters** outside the provided digits.

Consequences:

- Avoid expanding ops into forms like `1/x` or `/100` unless those digits are actually allowed.
- Prefer digit-free renderings for special operators:
  - reciprocal: `inv(x)` (not `1/x`)
  - percent: `pct(x)` or `x%` (but do not print `/100`)

### How should digit order interact with concatenation when Volgorde is enabled?

When **Volgorde = on**, concatenation can only join digits that are adjacent in the provided order, and the overall expression must consume digits in that order (as leaves of the expression tree).

---
