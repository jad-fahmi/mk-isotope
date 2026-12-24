# Contributing to MK-Isotope

MK-Isotope dogfoods its own deterministic verification boundary. All human and agent contributions must pass the same L1 sensors and architectural invariants.

## Before You Edit

1. Read [ARCHITECTURE.md](ARCHITECTURE.md) for unidirectional crate/layer boundaries.
2. Check [.agents/state/board.json](.agents/state/board.json) and active plans under `docs/plans/active/`.
3. Follow path-scoped rules:
   - Rust (`crates/**`, `apps/cli/**`, `apps/desktop/src-tauri/**`): [.agents/rules/rust-core.md](.agents/rules/rust-core.md)
   - Desktop UI (`apps/desktop/**`): [.agents/rules/desktop-ui.md](.agents/rules/desktop-ui.md) and [docs/plans/ui-spec.md](docs/plans/ui-spec.md)

## Required Verification Before Opening a PR

```bash
cargo fmt --all -- --check
cargo run -p mki-cli -- doctor
cargo run -p mki-cli -- check
pnpm --filter @mki/desktop build
cargo build -p mki-desktop
mki-hook stop
```

## Non-Negotiable Constraints

- **No weakened guardrails:** Do not modify `.claude/settings.json`, `.oxlintrc.json`, `tools/oxlint/`, `clippy.toml`, `rustfmt.toml`, `.agents/hooks/`, or `tests/acceptance-hidden/` unless explicitly scoped and approved by the Director.
- **No bash-only runtime hooks:** Core lifecycle logic must remain cross-platform Rust (Windows, macOS, Linux).
- **No reverse dependency edges:** `mki-core` stays pure (zero I/O or UI dependencies); `mki-hook` and `mkid` depend only on `mki-core`; UI components access Tauri APIs only via `apps/desktop/src/ipc/**`.
- **Keep `AGENTS.md` concise:** Strictly `<= 100` lines, table-of-contents and exact commands only.
