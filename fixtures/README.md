# Fixtures

This folder is intended for:

- golden output files (stable, deterministic)
- small regression inputs (digits + settings)
- performance sanity checks (optional)

We’ll start populating this once Milestone 1 produces repeatable outputs.

## Golden fixtures

Current stable best-mode fixtures (format: `n=expr`, where `?` means “no solution found”):

- `mvp_1-7-8-9_basic_0-20.txt` — basic ops, concat enabled, order disabled
- `golden_2-0-2-5_basic_0-50.txt` — basic ops, concat enabled, order disabled (covers duplicates + zero)
- `golden_4-4-4_basic_0-50.txt` — basic ops, concat enabled, order disabled (covers all-same digit)

These are asserted in `crates/solver/tests/*` and run on CI (`cargo test --workspace`).

### Regenerating

If solver scoring/semantics intentionally change, regenerate a fixture from the CLI:

```bash
cargo run -q -p telraam-cli -- --digits 2,0,2,5 --min 0 --max 50 \
  | awk 'match($0, /^[[:space:]]*([0-9]+) = (.*)$/, a) { print a[1]"="a[2] }' \
  > fixtures/golden_2-0-2-5_basic_0-50.txt
```
