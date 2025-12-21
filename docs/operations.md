# Operation Reference

This reference documents the operations supported by the solver, their domains, and how they render.

The overall constraint is: **rendered output must not contain digits that weren’t in the input**.

Notes:

- “Exact-only” means the solver only applies the operation when it can prove the result is an exact rational/integer.
- “Integer-only” means the operand must evaluate to a rational with denominator `1`.
- Safety caps exist to prevent runaway growth (e.g. factorial input limits).

Operator weights (used for “simplest”) live in `docs/decisions.md`.

---

## Binary operators

### `+` (addition)

- Domain: any rationals
- Result: exact rational
- Rendering: `a+b`

### `-` (subtraction)

- Domain: any rationals
- Result: exact rational
- Rendering: `a-b`

### `*` (multiplication)

- Domain: any rationals
- Result: exact rational
- Rendering: `a*b`

### `/` (division)

- Domain: any rationals, divisor must be non-zero
- Result: exact rational
- Rendering: `a/b`
- Invalid if: divisor is zero

### `^` (exponentiation) — optional

- Enabled by: CLI `--pow true`, desktop Settings “Power”
- Domain (restricted):
  - exponent must be **integer-only**
  - `|exponent| <= 12` (hard limit)
  - `0^0` is invalid by default, but can be treated as `1` via:
    - CLI `--pow-zero-zero-is-one true`
    - desktop Settings “Treat 0^0 as 1 (00=1)”
- Result: exact rational when applicable
- Rendering: `a^b`

### `root(n,x)` (nth root) — optional

- Enabled by: CLI `--root true`, desktop Settings “Root”
- Domain (restricted, exact-only):
  - `n` must be **integer-only** in `2..=12`
  - `x` must be a rational perfect `n`th power (both numerator/denominator are perfect `n`th powers)
- Result: exact rational
- Rendering: `root(n,x)`

---

## Unary operators

Unary operations are split into two configurable stages:

- **Start numbers**: applied only to digit literals / concatenations (smaller search space)
- **After binary**: applied to any intermediate value after binary combinations

### `sqrt(x)` — exact-only (depth-limited)

- Enabled by:
  - start: `--sqrt-start-depth {0..3}`
  - after: `--sqrt-after-depth {0..3}`
- Domain:
  - `x` must be a non-negative rational perfect square
- Result: exact rational
- Rendering: `sqrt(x)`

### `cbrt(x)` (cube root) — exact-only

- Enabled by: `--cbrt-start true`, `--cbrt-after true`
- Domain:
  - `x` must be a rational perfect cube
  - negative `x` is allowed (e.g. `cbrt(-8) = -2`)
- Result: exact rational
- Rendering: `cbrt(x)`

### `sqr(x)` (square)

- Enabled by: `--sqr-start true`, `--sqr-after true`
- Domain: any rational
- Result: exact rational
- Rendering: `sqr(x)`

### `cube(x)` (cube)

- Enabled by: `--cube-start true`, `--cube-after true`
- Domain: any rational
- Result: exact rational
- Rendering: `cube(x)`

### `inv(x)` (reciprocal, 1/x)

- Enabled by: `--inv-start true`, `--inv-after true`
- Domain: any non-zero rational
- Result: exact rational
- Rendering: `inv(x)`

### `x%` (percent)

- Enabled by: `--pct-start true`, `--pct-after true`
- Domain: any rational
- Result: `x / 100` (exact)
- Rendering: `x%` (rendered as percent, not as `/100`)

### `x!` (factorial) — integer-only (depth-limited)

- Enabled by:
  - start: `--fact-start-depth {0..2}`
  - after: `--fact-after-depth {0..2}`
- Domain:
  - `x` must be a non-negative integer
  - safety cap: `x <= 20`
- Result: exact integer (as rational)
- Rendering: `x!`

### `fac(fac)` (factorial-of-factorial) — integer-only

This corresponds to Telraam’s **Fac(Fac)** checkbox.

- Meaning: apply factorial twice, i.e. `(x!)!`
- Enabled by: factorial depth `2`
- Domain:
  - first factorial must be valid
  - safety caps still apply

### `x!!` (double factorial) — integer-only

This is separate from “factorial twice”.

- Enabled by: `--double-fact-start true`, `--double-fact-after true`
- Domain:
  - `x` must be a non-negative integer
  - safety cap: `x <= 20`
- Definition:
  - `0!! = 1`, `1!! = 1`
  - `n!! = n·(n-2)·(n-4)…`
- Rendering: `x!!`

### `!n` (subfactorial / derangements) — integer-only

- Enabled by: `--subfact-start true`, `--subfact-after true`
- Domain:
  - `n` must be a non-negative integer
  - safety cap: `n <= 20`
- Rendering: `!n`

### `gamma(n)` — integer-only

- Enabled by: `--gamma-start true`, `--gamma-after true`
- Domain:
  - `n` must be a positive integer
  - definition: `gamma(n) = (n-1)!`
  - safety cap aligned with factorial cap
- Rendering: `gamma(n)`

---

## Start-number constructions (decimals / repeating decimals)

These are not “operators” in the usual sense; they generate additional seed values from digit strings.

### `.digits` (finite decimals)

- Enabled by: `--dec-start true`
- Meaning: `.d1d2..dk = (d1d2..dk) / 10^k`
- Examples: `.8 = 8/10`, `.19 = 19/100`
- Restriction (current): leading-decimal form only (no `1.9`)

### `.digitsr` (tail-repeat form)

- Enabled by: `--repeat-start-max-len {0..4}`
- Meaning: `.d1..dkr = 0.d1..d(k-1)\overline{dk}`
- Examples: `.9r = 1`, `.19r = 0.2`, `.79r = 0.8`

### `.(digits)r` (block-repeat form)

- Enabled by: `--repeat-block-max-len {0..4}`
- Meaning: `.(d1..dk)r = 0.\overline{d1..dk} = (d1..dk) / (10^k - 1)`
- Example: `.(18)r = 18/99`
