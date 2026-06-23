//! In-memory connection history and snapshot storage.

use crate::models::{GraphPayload, GraphSnapshot};
use chrono::Utc;
use parking_lot::RwLock;
use std::collections::VecDeque;
use uuid::Uuid;

const MAX_SNAPSHOTS: usize = 360;
const MAX_HISTORY: usize = 10_000;

/// Trait for storing and retrieving graph history.
pub trait HistoryStore: Send + Sync {
    fn push(&self, payload: GraphPayload);
    fn snapshots(&self) -> Vec<GraphSnapshot>;
    fn snapshot_at(&self, index: usize) -> Option<GraphSnapshot>;
    fn latest(&self) -> Option<GraphPayload>;
    fn export_json(&self) -> String;
}

/// Ring-buffer backed history store.
pub struct InMemoryHistoryStore {
    snapshots: RwLock<VecDeque<GraphSnapshot>>,
    connection_log: RwLock<Vec<GraphPayload>>,
}

impl Default for InMemoryHistoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl InMemoryHistoryStore {
    pub fn new() -> Self {
        Self {
            snapshots: RwLock::new(VecDeque::with_capacity(MAX_SNAPSHOTS)),
            connection_log: RwLock::new(Vec::with_capacity(MAX_HISTORY)),
        }
    }
}

impl HistoryStore for InMemoryHistoryStore {
    fn push(&self, payload: GraphPayload) {
        let snapshot = GraphSnapshot {
            id: Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            payload: payload.clone(),
        };

        {
            let mut snapshots = self.snapshots.write();
            if snapshots.len() >= MAX_SNAPSHOTS {
                snapshots.pop_front();
            }
            snapshots.push_back(snapshot);
        }

        {
            let mut log = self.connection_log.write();
            if log.len() >= MAX_HISTORY {
                log.remove(0);
            }
            log.push(payload);
        }
    }

    fn snapshots(&self) -> Vec<GraphSnapshot> {
        self.snapshots.read().iter().cloned().collect()
    }

    fn snapshot_at(&self, index: usize) -> Option<GraphSnapshot> {
        self.snapshots.read().get(index).cloned()
    }

    fn latest(&self) -> Option<GraphPayload> {
        self.snapshots.read().back().map(|s| s.payload.clone())
    }

    fn export_json(&self) -> String {
        let snapshots = self.snapshots();
        serde_json::to_string_pretty(&snapshots).unwrap_or_else(|_| "[]".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::GraphStats;

    fn empty_payload() -> GraphPayload {
        GraphPayload {
            nodes: vec![],
            edges: vec![],
            stats: GraphStats {
                total_connections: 0,
                total_processes: 0,
                total_remote_hosts: 0,
                top_talkers: vec![],
                threats: vec![],
                timestamp: Utc::now(),
            },
        }
    }

    #[test]
    fn stores_and_retrieves_snapshots() {
        let store = InMemoryHistoryStore::new();
        store.push(empty_payload());
        assert_eq!(store.snapshots().len(), 1);
        assert!(store.latest().is_some());
    }
}
