//! Background monitoring orchestrator.

use crate::api::websocket::{GraphBroadcaster, WebSocketServer, WsState, DEFAULT_WS_PORT};
use crate::geo::locator::{CachedGeolocator, StubGeolocator};
use crate::graph::graph_builder::{GraphBuilder, NetScopeGraphBuilder};
use crate::history::store::{HistoryStore, InMemoryHistoryStore};
use crate::models::GraphPayload;
use crate::network::connections::{ConnectionDiscovery, NetstatDiscovery};
use crate::network::dns_resolver::CachedDnsResolver;
use crate::network::packet_monitor::PacketMonitor;
use crate::process::process_mapper::ProcessMapper;
use crate::threat::detector::DefaultThreatDetector;
use anyhow::Result;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use tracing::{error, info};

const SCAN_INTERVAL: Duration = Duration::from_secs(2);
const GRAPH_UPDATE_EVENT: &str = "graph-update";

/// Central application state shared across Tauri commands and the monitor loop.
pub struct AppState {
    pub ws: Arc<WsState>,
    pub history: Arc<InMemoryHistoryStore>,
    app_handle: AppHandle,
    discovery: NetstatDiscovery,
    graph_builder: NetScopeGraphBuilder<CachedDnsResolver, CachedGeolocator<StubGeolocator>, DefaultThreatDetector>,
}

impl AppState {
    pub fn new(ws: Arc<WsState>, app_handle: AppHandle) -> Self {
        let process_mapper = ProcessMapper::new();
        let packet_monitor = PacketMonitor::new();
        let discovery = NetstatDiscovery::new(process_mapper, packet_monitor);
        let graph_builder = NetScopeGraphBuilder::new(
            CachedDnsResolver::new(),
            CachedGeolocator::new(StubGeolocator),
            DefaultThreatDetector::new(),
        );

        Self {
            ws,
            history: Arc::new(InMemoryHistoryStore::new()),
            app_handle,
            discovery,
            graph_builder,
        }
    }

    pub fn history(&self) -> Arc<InMemoryHistoryStore> {
        Arc::clone(&self.history)
    }

    fn publish(&self, payload: GraphPayload) {
        self.history.push(payload.clone());
        self.ws.broadcast(payload.clone());
        if let Err(e) = self.app_handle.emit(GRAPH_UPDATE_EVENT, payload) {
            error!("failed to emit graph update event: {e}");
        }
    }
}

async fn scan_once(state: Arc<AppState>) {
    match state.discovery.discover() {
        Ok(connections) => {
            let count = connections.len();
            let payload = state.graph_builder.build(&connections);
            state.publish(payload);
            info!("discovered {count} connections");
        }
        Err(e) => {
            error!("connection discovery failed: {e:#}");
        }
    }
}

/// Runs the connection scan loop, broadcasting graph updates every 2 seconds.
pub async fn run_monitor(state: Arc<AppState>) -> Result<()> {
    info!("starting NetScope monitor (interval: {}s)", SCAN_INTERVAL.as_secs());

    // Scan immediately on startup so the UI is not empty for the first 2 seconds.
    scan_once(Arc::clone(&state)).await;

    let mut interval = tokio::time::interval(SCAN_INTERVAL);
    loop {
        interval.tick().await;
        scan_once(Arc::clone(&state)).await;
    }
}

/// Spawns the WebSocket server and monitor loop as background tasks.
pub fn spawn_background_services(app_handle: AppHandle) -> Arc<AppState> {
    let ws_server = WebSocketServer::new(DEFAULT_WS_PORT);
    let ws_state = ws_server.state();
    let app_state = Arc::new(AppState::new(ws_state, app_handle));

    let monitor_state = Arc::clone(&app_state);
    tauri::async_runtime::spawn(async move {
        if let Err(e) = run_monitor(monitor_state).await {
            error!("monitor loop exited: {e:#}");
        }
    });

    tauri::async_runtime::spawn(async move {
        if let Err(e) = ws_server.run().await {
            error!("websocket server exited: {e:#}");
        }
    });

    app_state
}
