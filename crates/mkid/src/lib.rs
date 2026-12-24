use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, Instant};

use mki_core::{DaemonState, HealthStatus};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DEFAULT_IPC_ADDR: &str = "127.0.0.1:47321";

pub fn build_health_status(uptime_ms: u64, endpoint: &str) -> HealthStatus {
    HealthStatus {
        service: "mkid".to_string(),
        version: VERSION.to_string(),
        core_version: mki_core::VERSION.to_string(),
        state: DaemonState::Nominal,
        platform: std::env::consts::OS.to_string(),
        ipc_endpoint: endpoint.to_string(),
        uptime_ms,
    }
}

pub fn query_ipc_health(addr: &str) -> Result<HealthStatus, String> {
    let parsed = addr
        .parse()
        .map_err(|e| format!("invalid ipc address '{addr}': {e}"))?;
    let mut stream = TcpStream::connect_timeout(&parsed, Duration::from_millis(150))
        .map_err(|e| format!("ipc connect failed: {e}"))?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(250)));

    stream
        .write_all(b"HEALTH\n")
        .map_err(|e| format!("ipc write failed: {e}"))?;

    let mut buf = String::new();
    stream
        .read_to_string(&mut buf)
        .map_err(|e| format!("ipc read failed: {e}"))?;

    serde_json::from_str(&buf).map_err(|e| format!("ipc decode failed: {e}"))
}

pub fn health_ping() -> HealthStatus {
    match query_ipc_health(DEFAULT_IPC_ADDR) {
        Ok(status) => status,
        Err(_) => build_health_status(0, "in-process://mkid-stub"),
    }
}

pub fn serve_stub_ipc(addr: &str, max_requests: Option<usize>) -> Result<(), String> {
    let listener = TcpListener::bind(addr).map_err(|e| format!("bind '{addr}' failed: {e}"))?;
    let started = Instant::now();
    let mut served = 0usize;

    for incoming in listener.incoming() {
        let mut stream = incoming.map_err(|e| format!("accept failed: {e}"))?;
        let mut req_buf = [0u8; 64];
        let _ = stream.read(&mut req_buf);

        let elapsed = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        let status = build_health_status(elapsed, addr);
        let payload = serde_json::to_string(&status).map_err(|e| format!("encode failed: {e}"))?;
        stream
            .write_all(payload.as_bytes())
            .map_err(|e| format!("write failed: {e}"))?;

        served = served.saturating_add(1);
        if let Some(limit) = max_requests {
            if served >= limit {
                break;
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn health_status_reports_nominal_and_core_version() {
        let status = build_health_status(42, "in-process://test");
        assert_eq!(status.service, "mkid");
        assert_eq!(status.core_version, mki_core::VERSION);
        assert_eq!(status.state, DaemonState::Nominal);
        assert_eq!(status.uptime_ms, 42);
    }

    #[test]
    fn loopback_ipc_roundtrip_serves_health() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        drop(listener);

        let server_addr = addr.clone();
        let handle = thread::spawn(move || serve_stub_ipc(&server_addr, Some(1)));

        thread::sleep(Duration::from_millis(40));
        let status = query_ipc_health(&addr).unwrap();
        assert_eq!(status.service, "mkid");
        assert_eq!(status.ipc_endpoint, addr);
        handle.join().unwrap().unwrap();
    }
}
