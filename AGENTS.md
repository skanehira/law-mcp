# Repository Guidelines

## Project Structure & Module Organization
- `src/`: Rust sources. Entry is `src/main.rs`. Add new modules under `src/<module>/mod.rs` or `src/<module>.rs`.
- `Cargo.toml` / `Cargo.lock`: crate metadata and dependency lockfile.
- `rust-toolchain.toml`: pinned toolchain (`1.89`). Keep CI in sync when bumping.
- `.github/workflows/`: CI (fmt, clippy, build, test, coverage), security audit, and release.
- `lawapi-v2.yaml`: API schema reference used by this project.
- `target/`: build artifacts (ignored).

## Build, Test, and Development Commands
- `cargo build` — compile the crate (debug). Use `--release` for optimized.
- `cargo run -- --name "Alice"` — run the CLI locally (example flag).
- `cargo fmt --all` / `cargo fmt --all -- --check` — format / verify formatting.
- `cargo clippy -- -D warnings` — lint and deny warnings (mirrors CI).
- `cargo test` or `cargo nextest run` — run unit/integration tests (if present).
- Coverage (optional): `cargo llvm-cov nextest --html` — open `coverage/index.html`.
- Release (CI-managed): GoReleaser cross-builds via `cargo-zigbuild`.

## Coding Style & Naming Conventions
- Rust 2024 edition, rustfmt defaults (4-space indent, max width per toolchain).
- Naming: `snake_case` for functions/modules, `CamelCase` for types/traits, `SCREAMING_SNAKE_CASE` for consts.
- CLI: prefer `clap` derive with short/long flags (see `Args` in `main.rs`).
- Keep functions small; isolate I/O from parsing/logic for testability.

## Testing Guidelines
- Unit tests: place in-module under `mod tests { ... }`.
- Integration tests: add files in `tests/` named `*_test.rs`.
- Aim to cover new/changed code; keep tests deterministic (no live network).
- Run: `cargo nextest run` (if installed) or `cargo test`.

## Commit & Pull Request Guidelines
- Use Conventional Commits: `feat:`, `fix:`, `docs:`, `test:`, `refactor:`, `ci:`, `build:`, `chore:`.
- PRs should: describe changes and rationale, link issues, include tests/docs as needed, and show example CLI usage.
- Pre-push: `cargo fmt --all && cargo clippy -- -D warnings && cargo build && cargo test`.
- CI must pass; avoid force-push after review unless requested.

## Security & Configuration Tips
- Do not commit secrets; rely on GitHub Actions secrets.
- Run `cargo audit` when updating dependencies.
- When upgrading Rust, update `rust-toolchain.toml` and verify CI/tooling.

## MUST
- Answer in Japanese
