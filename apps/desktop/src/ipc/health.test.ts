import { describe, expect, it } from "vitest";
import { fetchHealthPing, formatUptimeMs, isTauriRuntime } from "./health";

describe("health IPC adapter", () => {
  it("reports non-tauri runtime in node tests", () => {
    expect(isTauriRuntime()).toBe(false);
  });

  it("formats uptime with deterministic tabular padding", () => {
    expect(formatUptimeMs(0)).toBe("0000.000s");
    expect(formatUptimeMs(12345)).toBe("0012.345s");
  });

  it("returns degraded preview status outside Tauri host", async () => {
    const status = await fetchHealthPing();
    expect(status.service).toBe("mkid");
    expect(status.state).toBe("DEGRADED");
    expect(status.ipc_endpoint).toBe("preview://no-tauri-host");
  });
});
