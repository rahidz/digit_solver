# Changelog

All notable changes to **Telraam (Digit Solver)** will be documented in this file.

Until a stable `v1.0` release exists, breaking changes may occur between minor versions.

## [Unreleased]

- See the git history for the latest changes since the last tagged release.

## [0.1.0] - 2025-12-21

Initial functional release: a modern reimplementation of the classic Telraam workflow.

### Added

- Rust solver core (`crates/solver`) with deterministic “best expression” search.
- Rust CLI (`crates/cli`) for running solver configs and generating outputs.
- Tauri desktop UI (`apps/desktop`) with Solve + Settings tabs, status panel, and file output.
- Operations: `+ − × ÷` with parentheses and concatenation; optional `^` and `root(n,x)`; many unary ops
  (e.g. `sqrt`, factorial, double factorial, sqr/cube/cbrt, inv, percent, decimals/repeating decimals,
  subfactorial, gamma).
- Search instrumentation (counters + timing) and best-effort search budgets.
- Desktop local caching for best-mode runs; regression fixtures and CI checks.
- Project hygiene: contribution docs, issue templates, security policy, and Dependabot config.

