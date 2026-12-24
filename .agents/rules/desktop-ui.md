---
paths:
  - "apps/desktop/**"
---

# Desktop UI Rules

1. **Visual Specification:** Follow `docs/plans/ui-spec.md` tokens and constraints strictly.
2. **Flat Industrial Geometry:** Use `0px` radius for panels/containers, `2px` for controls/badges, `1px solid` structural hairlines, zero `box-shadow`, zero CSS gradients, and zero backdrop blur.
3. **Tabular Telemetry:** Render all version strings, counts, timestamps, ports, and hashes in monospace with `tabular-nums`.
4. **IPC Boundary:** Only `apps/desktop/src/ipc/**` may import from `@tauri-apps/*`. UI components must call typed functions from `src/ipc/*`.
5. **TypeScript Anti-Slop:** No `any`, no `as unknown as`, no `unknown` function parameter or return types, no `@ts-*` directives, and no inline comments except `// SAFETY:` or `// INVARIANT:`.
