use mki_core::HealthStatus;

#[tauri::command]
fn health_ping() -> HealthStatus {
    mkid::health_ping()
}

pub fn run() -> Result<(), tauri::Error> {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![health_ping])
        .run(tauri::generate_context!())
}

#[cfg(test)]
mod tests {
    use super::*;
    use mki_core::DaemonState;

    #[test]
    fn health_ping_returns_nominal_status() {
        let status = health_ping();
        assert_eq!(status.service, "mkid");
        assert_eq!(status.core_version, mki_core::VERSION);
        assert_eq!(status.state, DaemonState::Nominal);
    }
}
