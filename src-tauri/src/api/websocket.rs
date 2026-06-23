//! WebSocket API for streaming graph updates to the frontend.

use crate::models::GraphPayload;
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::IntoResponse,
    routing::get,
    Router,
};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::broadcast;
use tower_http::cors::{Any, CorsLayer};
use tracing::{error, info, warn};

pub const DEFAULT_WS_PORT: u16 = 9876;

/// Shared WebSocket server state.
#[derive(Clone)]
pub struct WsState {
    pub tx: broadcast::Sender<GraphPayload>,
}

/// Trait for broadcasting graph updates to subscribers.
pub trait GraphBroadcaster: Send + Sync {
    fn broadcast(&self, payload: GraphPayload);
    fn subscribe(&self) -> broadcast::Receiver<GraphPayload>;
}

impl GraphBroadcaster for WsState {
    fn broadcast(&self, payload: GraphPayload) {
        let _ = self.tx.send(payload);
    }

    fn subscribe(&self) -> broadcast::Receiver<GraphPayload> {
        self.tx.subscribe()
    }
}

/// WebSocket server for real-time graph streaming.
pub struct WebSocketServer {
    state: Arc<WsState>,
    port: u16,
}

impl WebSocketServer {
    pub fn new(port: u16) -> Self {
        let (tx, _) = broadcast::channel(16);
        Self {
            state: Arc::new(WsState { tx }),
            port,
        }
    }

    pub fn state(&self) -> Arc<WsState> {
        Arc::clone(&self.state)
    }

    pub async fn run(self) -> anyhow::Result<()> {
        let app = Router::new()
            .route("/ws", get(ws_handler))
            .route("/health", get(|| async { "ok" }))
            .layer(
                CorsLayer::new()
                    .allow_origin(Any)
                    .allow_methods(Any)
                    .allow_headers(Any),
            )
            .with_state(self.state);

        let addr = SocketAddr::from(([127, 0, 0, 1], self.port));
        info!("NetScope WebSocket server listening on ws://127.0.0.1:{}/ws", self.port);

        let listener = tokio::net::TcpListener::bind(addr).await?;
        axum::serve(listener, app).await?;
        Ok(())
    }
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<Arc<WsState>>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(mut socket: WebSocket, state: Arc<WsState>) {
    let mut rx = state.tx.subscribe();

    loop {
        tokio::select! {
            msg = rx.recv() => {
                match msg {
                    Ok(payload) => {
                        let json = match serde_json::to_string(&payload) {
                            Ok(j) => j,
                            Err(e) => {
                                error!("failed to serialize graph payload: {e}");
                                continue;
                            }
                        };
                        if socket.send(Message::Text(json.into())).await.is_err() {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(n)) => {
                        warn!("websocket client lagged {n} messages");
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(Message::Ping(data))) => {
                        if socket.send(Message::Pong(data)).await.is_err() {
                            break;
                        }
                    }
                    Some(Err(e)) => {
                        error!("websocket error: {e}");
                        break;
                    }
                    _ => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broadcaster_creates_receiver() {
        let server = WebSocketServer::new(9877);
        let state = server.state();
        let _rx = state.tx.subscribe();
    }
}
