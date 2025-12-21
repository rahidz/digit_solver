# Contributing

Thanks for helping improve Telraam (Digit Solver).

## Development setup

- Rust toolchain (stable): `rustup update`
- Build and test:

```bash
cargo test --workspace
```

## Project structure

- Solver logic lives in `crates/solver` and must remain UI-agnostic.
- The CLI in `crates/cli` is a thin wrapper over the solver library.
- The desktop UI will live in `apps/desktop`.

## Pull requests

- Prefer small, focused PRs.
- Add tests for solver logic where feasible.
- Keep outputs deterministic (stable ordering + deterministic tie-breaks).

