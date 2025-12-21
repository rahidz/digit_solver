# Examples

These examples are primarily for the CLI. The desktop app exposes the same settings via the Settings tab.

---

## Basic run (best-only)

Compute best expressions for `0..=200` from digits `1,7,8,9` using only `+ − × ÷` and concatenation:

```bash
cargo run -p telraam-cli -- --digits 1,7,8,9 --min 0 --max 200
```

For a tiny range (0..=20), the stable golden outputs are in:

- `fixtures/mvp_1-7-8-9_basic_0-20.txt`

---

## Duplicate digits / zeros

The solver supports repeated digits and zeros:

```bash
cargo run -p telraam-cli -- --digits 2,0,2,5 --min 0 --max 50
```

Stable golden output (basic ops) is in:

- `fixtures/golden_2-0-2-5_basic_0-50.txt`

---

## All-same digits

```bash
cargo run -p telraam-cli -- --digits 4,4,4 --min 0 --max 50
```

Stable golden output (basic ops) is in:

- `fixtures/golden_4-4-4_basic_0-50.txt`

---

## Enabling extra operators

Enable exponentiation and nth-root (restricted, exact-only):

```bash
cargo run -p telraam-cli -- --digits 1,7,8,9 --min 0 --max 200 --pow true --root true
```

Enable factorial / double factorial:

```bash
cargo run -p telraam-cli -- --digits 2,0,2,6 --min 0 --max 100 \
  --fact-after-depth 2 \
  --double-fact-start true
```

Enable repeating-decimal start numbers:

```bash
cargo run -p telraam-cli -- --digits 1,7,8,9 --min 0 --max 200 \
  --repeat-start-max-len 2 \
  --repeat-block-max-len 3
```

---

## Search budgets

Budgets can stop the search early (results may be incomplete):

```bash
cargo run -p telraam-cli -- --digits 1,7,8,9 --min 0 --max 200 --time-limit-ms 250
```

Or cap the search space:

```bash
cargo run -p telraam-cli -- --digits 1,7,8,9 --min 0 --max 200 \
  --max-candidates-generated 500000 \
  --max-states-visited 1000
```

---

## Disk cache (CLI)

The CLI can cache best-only results on disk (keyed by digits + settings) to speed up repeat runs:

```bash
cargo run -p telraam-cli -- --digits 1,7,8,9 --min 0 --max 200 --cache true
```

Notes:

- Cache is **best-only** (it is not used for `--all`).
- Cache is skipped when budgets are enabled (`--time-limit-ms`, `--max-*`), to avoid caching partial runs.
