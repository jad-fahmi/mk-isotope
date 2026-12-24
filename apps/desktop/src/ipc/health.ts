import { invoke } from "@tauri-apps/api/core";

export type DaemonState = "NOMINAL" | "DEGRADED" | "SCRAM";

export interface HealthStatus {
  readonly service: string;
  readonly version: string;
  readonly core_version: string;
  readonly state: DaemonState;
  readonly platform: string;
  readonly ipc_endpoint: string;
  readonly uptime_ms: number;
}

export function isTauriRuntime(): boolean {
  return "__TAURI_INTERNALS__" in globalThis;
}

export function formatUptimeMs(uptimeMs: number): string {
  const seconds = Math.floor(uptimeMs / 1000);
  const millis = uptimeMs % 1000;
  return `${String(seconds).padStart(4, "0")}.${String(millis).padStart(3, "0")}s`;
}

export async function fetchHealthPing(): Promise<HealthStatus> {
  if (!isTauriRuntime()) {
    return {
      service: "mkid",
      version: "0.1.0",
      core_version: "0.1.0",
      state: "DEGRADED",
      platform: "web-preview",
      ipc_endpoint: "preview://no-tauri-host",
      uptime_ms: 0,
    };
  }
  return invoke<HealthStatus>("health_ping");
}
