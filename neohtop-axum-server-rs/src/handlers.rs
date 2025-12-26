
use tracing::error;
use axum::extract::State;
use serde_json::json;
use serde::{Deserialize, Serialize};
use axum::{
    http::StatusCode,
    Json,
    response::IntoResponse,
};
use crate::state::AppState;
use crate::monitoring::{ProcessInfo, ProcessMonitor, SystemStats};

async fn get_processes(
    State(state):& State<AppState>,
) -> Result<(Vec<ProcessInfo>, SystemStats), String> {
    let mut sys = state.sys.lock().map_err(|e| e.to_string())?;
    let mut disks = state.disks.lock().map_err(|e| e.to_string())?;
    let mut networks = state.networks.lock().map_err(|e| e.to_string())?;
    sys.refresh_all();
    disks.refresh(true);
    networks.refresh(true);

    let mut process_monitor = state.process_monitor.lock().map_err(|e| e.to_string())?;
    let mut system_monitor = state.system_monitor.lock().map_err(|e| e.to_string())?;

    let processes = process_monitor.collect_processes(&sys)?;
    let system_stats = system_monitor.collect_stats(&sys, &networks, &disks);

    Ok((processes, system_stats))
}

pub async fn get_processes_entry_handler(state: State<AppState>) -> impl IntoResponse {
    match get_processes(&state).await {
        Ok(e) => (StatusCode::OK, Json(json!(e))),
        Err(err) => {
            error!("Error getting processes {:?}",err);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!(err)))
        }
    }
}

pub async fn kill_process(pid: u32, State(state): &State<AppState>) -> Result<bool, String> {
    let sys = state.sys.lock().map_err(|e| e.to_string())?;
    Ok(ProcessMonitor::kill_process(&sys, pid))
}

#[derive(Deserialize, Serialize)]   
pub(crate) struct KillProcessRequest {
    pid: u32,
} 
pub(crate) async fn post_kill_process_handler(
    state: State<AppState>,
    Json(payload): Json<KillProcessRequest>,
) -> impl IntoResponse {
    match kill_process(payload.pid, &state).await {
        Ok(success) => (StatusCode::OK, Json(json!(success))),
        Err(err) => {
            error!("Error killing process: {}", err);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!(err)))
        }
    }
}


pub(crate) async fn get_platform_handler() -> impl IntoResponse {
    #[cfg(target_os = "windows")]
    let platform = "windows";
    #[cfg(target_os = "linux")]
    let platform = "linux";
    #[cfg(target_os = "macos")]
    let platform = "macos";
    (StatusCode::OK, platform)
}
