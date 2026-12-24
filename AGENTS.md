# MK-Isotope Agent Index

Local-first deterministic control plane (`mkid`) and verification boundary for external coding agents.

## Canonical Documents

| Document | Scope |
| :--- | :--- |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Crate dependency DAG, module ownership, invariants |
| [docs/plans/active/001-foundation.md](docs/plans/active/001-foundation.md) | Active Phase 1 execution plan |
| [docs/plans/ui-spec.md](docs/plans/ui-spec.md) | Desktop instrumentation design tokens and visual rules |
| [docs/QUALITY_SCORE.md](docs/QUALITY_SCORE.md) | Baseline verification and quality metrics |
| [.agents/state/board.json](.agents/state/board.json) | Schema-validated task board |
| [.agents/rules/rust-core.md](.agents/rules/rust-core.md) | Path-scoped rules for `crates/**` |
| [.agents/rules/desktop-ui.md](.agents/rules/desktop-ui.md) | Path-scoped rules for `apps/desktop/**` |

## Commands

### Unified Verification
- `cargo run -p mki-cli -- doctor` — Verify toolchain and repo governance contract
- `cargo run -p mki-cli -- check` — Run unified L1 Rust and TypeScript sensors
- `cargo install --path crates/mki-hook --force` — Install compiled `mki-hook` binary on `PATH`

### Rust Workspace
- `cargo test` — Run all workspace unit and integration tests
- `cargo clippy --all-targets -- -D warnings` — Lint all targets with warnings denied
- `cargo fmt --all -- --check` — Check Rust formatting
- `cargo build -p mki-desktop` — Verify Tauri backend compilation

### TypeScript & Desktop Shell
- `pnpm install` — Install workspace JS dependencies
- `pnpm lint` — Run Oxlint with `mki-anti-slop` rules
- `pnpm typecheck` — Run strict `tsc --noEmit` across TS packages
- `pnpm test` — Run Vitest unit tests
- `pnpm --filter @mki/desktop build` — Build desktop frontend bundle

### Hook CLI (Exit Code 2 on Policy/Sensor Failure)
- `mki-hook pre-tool-use` — Guardrail check prior to tool execution
- `mki-hook post-tool-use` — Protected-path diff check and fast L1 sensors
- `mki-hook stop` — Full protected-path check, L1 sensors, and retry budget enforcement
