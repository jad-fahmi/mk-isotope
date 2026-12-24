# MK-Isotope Architecture

MK-Isotope is a local-first Deterministic Agentic Control Plane that wraps external coding agent CLIs at the boundary using worktrees, compiled lifecycle hooks, hidden acceptance oracles, and evidence packets. Managed repositories remain 100% portable plain Git files with zero proprietary database lock-in.

## Unidirectional Dependency Graph

```text
apps/desktop (React UI -> src/ipc/*)
        │ Tauri IPC
        ▼
apps/desktop/src-tauri ──────┐
                             ├──▶ crates/mkid ──▶ crates/mki-core
apps/cli (mki) ──────────────┘

crates/mki-hook ────────────────────────────────▶ crates/mki-core
```

### Dependency Rules
1. `crates/mki-core` has zero I/O, networking, process execution, or UI dependencies (`serde` and `serde_json` only).
2. `crates/mkid` depends only on `crates/mki-core` (plus standard/IPC transport crates).
3. `crates/mki-hook` depends only on `crates/mki-core` (never on `mkid`, `apps/cli`, or `apps/desktop`).
4. `apps/cli` and `apps/desktop/src-tauri` depend on `crates/mkid` and `crates/mki-core`.
5. Zero reverse edges: lower layers must never import or reference upper layers.
6. Within `apps/desktop/src/**`, `@tauri-apps/*` APIs may be imported only inside `apps/desktop/src/ipc/**`.

## Module Ownership

| Path | Package / Crate | Responsibility |
| :--- | :--- | :--- |
| `crates/mki-core` | `mki-core` | Pure domain schemas (`RiskTier`, `WorktreeBay`, `TaskBoard`, `EvidencePacket`, `TcpacTelemetry`, `HealthStatus`) |
| `crates/mki-hook` | `mki-hook` | Compiled cross-platform hook CLI (`pre-tool-use`, `post-tool-use`, `stop`), protected-path tamper detection, retry counter, exit-code-2 gate |
| `crates/mkid` | `mkid` | Background runtime daemon and local IPC health/status protocol (stub in Phase 1) |
| `apps/cli` | `mki-cli` (`mki`) | Developer and agent CLI: `mki doctor` (toolchain + repo contract) and `mki check` (unified L1 sensors) |
| `apps/desktop` | `@mki/desktop` | Tauri v2 + React + strict TypeScript + Tailwind v4 control-plane shell |
| `apps/desktop/src-tauri` | `mki-desktop` | Tauri v2 host exposing typed IPC commands backed by `mkid` and `mki-core` |
| `tools/oxlint` | local plugin | Custom Oxlint anti-slop rules (`no-double-assertion`, `no-unknown-boundaries`, `no-routine-comments`) |

## Canonical Invariants

1. **Cross-Platform Native Hooks:** Core hook logic lives in the compiled Rust `mki-hook` binary, never in bash-only scripts.
2. **Exit-Code-2 Enforcement:** `mki-hook` exits `0` on pass and strictly `2` on any tampering violation, sensor failure, or retry budget exhaustion (never exit `1`).
3. **Protected Control Surface:** Agents cannot modify `.agents/hooks/**`, `.claude/settings.json`, `tests/acceptance-hidden/**`, `.oxlintrc.json`, `tools/oxlint/**`, `clippy.toml`, or `rustfmt.toml`.
4. **Rust Strictness:** Workspace Clippy lints deny `unwrap_used`, `expect_used` (outside tests), `panic`, and `todo`.
5. **TypeScript Strictness:** Oxlint denies `any`, `as unknown as`, `unknown` function boundaries, `@ts-*` suppressions, cross-layer imports, and comments other than `// SAFETY:` or `// INVARIANT:`.
6. **Industrial UI Contract:** `apps/desktop` adheres strictly to `docs/plans/ui-spec.md` (flat 2D geometry, `1px` hairlines, tabular monospace telemetry, zero gradients, zero drop shadows).
