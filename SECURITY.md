# Security Policy

## Security Model

MK-Isotope is designed as a local-first deterministic control boundary for external coding agents:

- **Protected Control Surface:** `.claude/settings.json`, `.agents/hooks/**`, `tests/acceptance-hidden/**`, and static linter configurations are protected by both agent permission deny rules and compiled `mki-hook` diff inspection (strict exit code `2`).
- **Secret Isolation:** Reading `.env` and `.env.*` files is explicitly denied in `.claude/settings.json`, and `.env*` files are excluded via `.gitignore`.
- **Destructive Command Blocking:** Force-push, hard reset, and destructive clean operations are denied at the agent configuration boundary.
- **Planned Containment:** OS-level process sandboxing (Seatbelt, bubblewrap, AppContainer) and credential-isolated proxies are scheduled for subsequent phases and are not yet active in Phase 1.

## Reporting a Vulnerability

Please **do not** open a public GitHub issue for security vulnerabilities or guardrail bypasses.

Report vulnerabilities privately using GitHub Security Advisories on the `jad-fahmi/mk-isotope` repository, including:
- Affected crate, hook, or configuration path
- Minimal reproduction steps and platform (Windows / macOS / Linux)
- Expected vs. observed exit code or boundary behavior
