# AGENT.md

This file provides guidance to [Claude Code](https://claude.ai/code) when working with code in this repository.

## Repository Purpose

## Key Files

## Best Practices

- Add new packages using `cargo add <package-name>`, don't add them manually to Cargo.toml. This ensures the latest version.
- Run `cargo test` and `cargo clippy` before committing.
- Prefer extending `parse` to handle precedence/parens over patching around its current single-operator limitation.
- When adding new public functions to the library, add a matching Criterion bench in `benches/bench.rs` so regressions are visible.
- Replace `panic!`/`unwrap` with the error types in `src/types/error.rs` when touching surrounding code — don't leave new panics in the tokenize/parse path.
