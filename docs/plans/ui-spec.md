# MK-ISOTOPE — Visual Design & Component Specification (`ui-spec.md`)

**Aesthetic Mandate:** Cold, high-density military-scientific instrumentation (avionics display meets nuclear test-range console). Every pixel carries operational telemetry or triggers a deterministic control. Zero consumer-SaaS warmth, zero generic AI tropes.

---

## 1. Hard Visual Constraints (Anti-Slop UI Rules)

Any coding agent editing `apps/desktop/**` must enforce these invariants strictly:
- **Flat 2D Geometry Only:** `box-shadow: none`, zero CSS gradients, zero backdrop blur / glassmorphism, zero 3D bevels.
- **Hard Mechanical Borders:** `1px solid` structural hairlines define hierarchy instead of elevation or whitespace bloat. Border radius is strictly `0px` (containers/panels) or `2px` (buttons/badges/inputs).
- **Zero Decorative AI Clichés:** No sparkle icons, no chat bubbles, no animated agent avatars, no "AI is thinking..." shimmer text, no toast notification spam, no audio alerts.
- **Strict Tabular Telemetry:** Every number, token count, USD figure, percentage, port, timestamp, and SHA-256 hash MUST render in monospace with `font-variant-numeric: tabular-nums` so live telemetry never jitters horizontally.
- **Pull-Based Calm:** Active bays display quiet static state stamps (`IDLE`, `BUSY`, `WAITING`, `SCRAM`). Motion is restricted exclusively to a single 1px hairline progress tick or terminal cursor.

---

## 2. Color System & Design Tokens (`tokens.css` / Tailwind v4 `@theme`)

Dark-first tungsten/obsidian chassis with high-contrast signal colors reserved strictly for operational state—never decorative branding.

```css
@theme {
  /* Chassis Surfaces (Flat, High-Density Step Ladder) */
  --color-chassis-0: #0A0C0E;      /* Deepest recess: PTY terminal, diff wells */
  --color-chassis-1: #111417;      /* Primary workspace canvas */
  --color-chassis-2: #171B20;      /* Panel & bay surface */
  --color-chassis-3: #1E242B;      /* Hover / active header / interactive fill */

  /* Structural Hairlines */
  --color-grid-subtle: #252C34;    /* Internal table & matrix dividers */
  --color-grid-strong: #38424D;    /* Bay boundaries, active inputs */
  --color-grid-focus: #E6EDF3;     /* Keyboard focus ring (1px solid, 0 blur) */

  /* Typography Ink */
  --color-ink-primary: #E6EDF3;    /* Primary data, IDs, headings */
  --color-ink-secondary: #95A1AE;  /* Labels, metadata, secondary values */
  --color-ink-muted: #5A6572;      /* Inactive bays, zero states, rules */

  /* Operational Signal Palette (Strictly Functional) */
  --color-sig-nominal: #2AD678;    /* Gate PASS, Smart Zone 0-55%, Hardened */
  --color-sig-amber: #F5B700;      /* WAITING for Director, Context 55-75%, T2 */
  --color-sig-scram: #FF3B30;      /* SCRAM halt, Gate FAIL, Tamper alert, T3 */
  --color-sig-active: #38BDF8;     /* BUSY execution, active bay focus, IPC live */
  --color-sig-oracle: #C084FC;     /* ORACLE-0 hidden vault & Blind Verifier L4 */

  /* Subtle Surface Tints (10-14% alpha equivalent, flat hex on chassis-2) */
  --color-tint-nominal: #142B22;
  --color-tint-amber: #2B2412;
  --color-tint-scram: #2E1618;
  --color-tint-active: #142633;
  --color-tint-oracle: #241930;

  /* Geometry & Spacing */
  --radius-panel: 0px;
  --radius-control: 2px;
  --spacing-unit: 4px;
}