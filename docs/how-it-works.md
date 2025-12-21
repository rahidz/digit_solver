# How It Works

This project solves a “generalized four-fours” style problem:

- you provide **exactly 3 or 4 digits** (e.g. `1,7,8,9`)
- you choose a target range (default `0..=200`)
- the solver searches for the **simplest** expression for each whole number in that range
- expressions may use only:
  - the provided digits (respecting duplicates), and
  - the enabled operations (binary/unary), and
  - parentheses for grouping

The key constraint is **digit purity**: rendered output must not contain any digit that wasn’t in the input.

---

## High-level approach

The solver is a dynamic-programming search over “ways to combine digits”.

1) **Seed expressions (digit literals)**
   - Start from the input digits.
   - Optionally build concatenations (e.g. `1` and `7` → `17`).
   - Optionally apply unary “start number” operations (e.g. `sqrt(81)` from `81`).

2) **Combine sub-expressions**
   - Take two already-built expressions that use disjoint digit subsets.
   - Combine them with enabled binary operators (`+ − × ÷` plus optional `^` / `root`).

3) **Optionally apply unary-after-binary**
   - After a binary combination, optionally apply unary operations again
     (controlled separately from “start number” unary ops).

4) **Keep only the best candidates**
   - For each DP state and each numeric value, retain only the best `K` expressions
     (configurable) to prevent blow-up.

5) **Read off results for the requested targets**
   - For each integer target `n`, choose the best expression that evaluates exactly to `n`.

---

## DP states: ordered vs unordered

The classic Telraam “Volgorde” checkbox is supported as two different DP schemes:

### Unordered (Volgorde = off)

Digits are treated as a **multiset**. The solver uses a **subset DP**:

- each digit position corresponds to a bit in a mask
- a state is a bitmask like `0b1011` meaning “use digits 0,1,3”
- combine two states by splitting a mask into two disjoint masks

This is the default and generally yields more solutions.

### Ordered (Volgorde = on)

Digits must appear in the expression leaves in the given left-to-right order.

The solver uses an **interval DP**:

- a state is a contiguous interval `[i..j)`
- concatenation is only allowed for adjacent digits in order
- combine by splitting an interval at a cut point `k`

Ordered mode is stricter but matches the original workflow.

---

## Exact evaluation (no floating point)

All evaluation is performed with **exact rationals**:

- addition/subtraction/multiplication/division are exact
- rationals are normalized (reduced fraction) for stable deduplication
- operations with invalid domains are rejected (e.g. divide by zero)

For “exact-only” operations like `sqrt`/`root`/`cbrt`, the solver only applies them when the
result is provably a rational/integer (e.g. perfect squares/cubes/powers).

---

## “Simplest” expression selection

“Simplest” is not universal, so the solver uses a deterministic scoring function:

1) **weighted operator cost** (primary)
2) **shorter rendered length** (secondary)
3) **lexicographic tie-break** (for determinism)

The operator weights and key semantic decisions are documented in `docs/decisions.md`.

---

## Controlling search size (pruning + budgets)

There are two categories of controls:

### Pruning controls (structural)

- keep only the best `K` expressions per value per state (`keep_per_value`)
- cap expression render length / cost (optional)
- cap rational numerator/denominator magnitudes (prevents explosion)

### Search budgets (best-effort early stop)

The solver supports stopping early when any of these budgets are exceeded:

- max candidates generated
- max DP states visited
- wall-clock time limit (ms)

If budgets trigger, results are marked as **incomplete**.

---

## Determinism and regression fixtures

The solver is designed to be reproducible:

- stable sorting and tie-breaking
- canonicalization in unordered mode for commutative/associative operators
- exact arithmetic (no floating drift)

Golden fixtures under `fixtures/` are asserted by tests in `crates/solver/tests/` to catch regressions.

