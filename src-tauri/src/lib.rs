#![allow(clippy::too_many_arguments)]

pub mod api;
pub mod geo;
pub mod graph;
pub mod history;
pub mod models;
pub mod monitor;
pub mod network;
pub mod process;
pub mod threat;

use crate::history::store::HistoryStore;
use crate::models::{GraphPayload, GraphSnapshot};
use crate::monitor::AppState;
use std::sync::Arc;
use tauri::Manager;
use tauri::State;
use tracing_subscriber::EnvFilter;

/// Returns the latest graph payload from history.
#[tauri::command]
fn get_latest_graph(state: State<'_, Arc<AppState>>) -> Option<GraphPayload> {
    state.history().latest()
}

/// Returns all stored snapshots for timeline replay.
#[tauri::command]
fn get_snapshots(state: State<'_, Arc<AppState>>) -> Vec<GraphSnapshot> {
    state.history().snapshots()
}

/// Returns a snapshot at a specific timeline index.
#[tauri::command]
fn get_snapshot_at(state: State<'_, Arc<AppState>>, index: usize) -> Option<GraphSnapshot> {
    state.history().snapshot_at(index)
}

/// Exports the full connection history as pretty-printed JSON.
#[tauri::command]
fn export_graph_json(state: State<'_, Arc<AppState>>) -> String {
    state.history().export_json()
}

/// Returns the WebSocket port the frontend should connect to.
#[tauri::command]
fn get_ws_port() -> u16 {
    crate::api::websocket::DEFAULT_WS_PORT
}

/// Export test-only pipeline builder for integration tests.
#[cfg(test)]
pub mod test_support {
    pub use crate::geo::locator::{CachedGeolocator, StubGeolocator};
    pub use crate::graph::graph_builder::{GraphBuilder, NetScopeGraphBuilder};
    pub use crate::models::{Connection, Protocol};
    pub use crate::network::dns_resolver::CachedDnsResolver;
    pub use crate::threat::detector::DefaultThreatDetector;
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("netscope=info")))
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_state = monitor::spawn_background_services(app.handle().clone());
            app.manage(app_state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_latest_graph,
            get_snapshots,
            get_snapshot_at,
            export_graph_json,
            get_ws_port,
        ])
        .run(tauri::generate_context!())
        .expect("error while running NetScope");
}
