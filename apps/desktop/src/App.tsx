import { useCallback, useEffect, useState } from "react";
import { fetchHealthPing, formatUptimeMs, type DaemonState, type HealthStatus } from "./ipc/health";

function stateBadgeClass(state: DaemonState): string {
  switch (state) {
    case "NOMINAL":
      return "border-sig-nominal bg-tint-nominal text-sig-nominal";
    case "DEGRADED":
      return "border-sig-amber bg-tint-amber text-sig-amber";
    case "SCRAM":
      return "border-sig-scram bg-tint-scram text-sig-scram";
  }
}

export function App(): React.JSX.Element {
  const [health, setHealth] = useState<HealthStatus | null>(null);
  const [error, setError] = useState<string | null>(null);

  const runPing = useCallback(async (): Promise<void> => {
    setError(null);
    try {
      const response = await fetchHealthPing();
      setHealth(response);
    } catch (err) {
      setError(err instanceof Error ? err.message : "IPC_PING_FAILURE");
    }
  }, []);

  useEffect(() => {
    let active = true;
    fetchHealthPing()
      .then((response) => {
        if (active) {
          setHealth(response);
          setError(null);
        }
      })
      .catch((err) => {
        if (active) {
          setError(err instanceof Error ? err.message : "IPC_PING_FAILURE");
        }
      });
    return () => {
      active = false;
    };
  }, []);

  const currentState: DaemonState = error !== null ? "SCRAM" : (health?.state ?? "DEGRADED");

  return (
    <div className="min-h-screen bg-chassis-1 text-ink-primary p-4 flex flex-col gap-4">
      <header className="bg-chassis-2 border border-grid-strong px-3 py-2 flex items-center justify-between">
        <div className="flex items-center gap-3">
          <span className="telemetry-mono text-xs font-semibold tracking-wider text-ink-primary">
            MK-ISOTOPE // CONTROL PLANE
          </span>
          <span className="telemetry-mono text-xs text-ink-secondary">PHASE-1 SKELETON</span>
        </div>
        <div className="flex items-center gap-2">
          <span
            className={`telemetry-mono text-xs px-2 py-0.5 border rounded-[2px] ${stateBadgeClass(currentState)}`}
          >
            {currentState}
          </span>
          <button
            type="button"
            onClick={() => {
              void runPing();
            }}
            className="telemetry-mono text-xs px-2.5 py-0.5 bg-chassis-3 border border-grid-strong rounded-[2px] text-ink-primary hover:border-grid-focus focus:outline-none focus:border-grid-focus cursor-pointer"
          >
            HEALTH PING
          </button>
        </div>
      </header>

      <main className="bg-chassis-2 border border-grid-strong">
        <div className="border-b border-grid-subtle px-3 py-1.5 flex items-center justify-between bg-chassis-0">
          <span className="telemetry-mono text-xs text-ink-secondary">RUST DAEMON TELEMETRY</span>
          <span className="telemetry-mono text-xs text-ink-muted">IPC: health_ping</span>
        </div>

        {error !== null ? (
          <div className="p-3 bg-tint-scram border-t border-sig-scram telemetry-mono text-xs text-sig-scram">
            ERR: {error}
          </div>
        ) : null}

        <table className="w-full border-collapse text-left">
          <tbody>
            <tr className="border-b border-grid-subtle">
              <th className="px-3 py-1.5 w-48 telemetry-mono text-xs font-normal text-ink-secondary border-r border-grid-subtle">
                SERVICE
              </th>
              <td className="px-3 py-1.5 telemetry-mono text-xs text-ink-primary">
                {health?.service ?? "--"}
              </td>
            </tr>
            <tr className="border-b border-grid-subtle">
              <th className="px-3 py-1.5 telemetry-mono text-xs font-normal text-ink-secondary border-r border-grid-subtle">
                DAEMON VERSION
              </th>
              <td className="px-3 py-1.5 telemetry-mono text-xs text-ink-primary">
                {health?.version ?? "--"}
              </td>
            </tr>
            <tr className="border-b border-grid-subtle">
              <th className="px-3 py-1.5 telemetry-mono text-xs font-normal text-ink-secondary border-r border-grid-subtle">
                CORE SCHEMA VERSION
              </th>
              <td className="px-3 py-1.5 telemetry-mono text-xs text-ink-primary">
                {health?.core_version ?? "--"}
              </td>
            </tr>
            <tr className="border-b border-grid-subtle">
              <th className="px-3 py-1.5 telemetry-mono text-xs font-normal text-ink-secondary border-r border-grid-subtle">
                PLATFORM
              </th>
              <td className="px-3 py-1.5 telemetry-mono text-xs text-ink-primary">
                {health?.platform ?? "--"}
              </td>
            </tr>
            <tr className="border-b border-grid-subtle">
              <th className="px-3 py-1.5 telemetry-mono text-xs font-normal text-ink-secondary border-r border-grid-subtle">
                IPC ENDPOINT
              </th>
              <td className="px-3 py-1.5 telemetry-mono text-xs text-sig-active">
                {health?.ipc_endpoint ?? "--"}
              </td>
            </tr>
            <tr>
              <th className="px-3 py-1.5 telemetry-mono text-xs font-normal text-ink-secondary border-r border-grid-subtle">
                UPTIME
              </th>
              <td className="px-3 py-1.5 telemetry-mono text-xs text-ink-primary">
                {health !== null ? formatUptimeMs(health.uptime_ms) : "--"}
              </td>
            </tr>
          </tbody>
        </table>
      </main>
    </div>
  );
}
