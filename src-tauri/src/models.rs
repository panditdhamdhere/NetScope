//! Shared data models for NetScope graph and connection state.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Network protocol type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Protocol {
    Tcp,
    Udp,
}

impl std::fmt::Display for Protocol {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Protocol::Tcp => write!(f, "TCP"),
            Protocol::Udp => write!(f, "UDP"),
        }
    }
}

/// A single network connection discovered on the system.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Connection {
    pub pid: u32,
    pub process_name: String,
    pub protocol: Protocol,
    pub local_ip: String,
    pub local_port: u16,
    pub remote_ip: String,
    pub remote_port: u16,
    pub state: String,
    pub hostname: String,
    pub bytes_sent: u64,
    pub bytes_received: u64,
}

/// Unique key for deduplicating connections within a scan cycle.
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct ConnectionKey {
    pub pid: u32,
    pub protocol: Protocol,
    pub local_ip: String,
    pub local_port: u16,
    pub remote_ip: String,
    pub remote_port: u16,
}

impl Connection {
    pub fn key(&self) -> ConnectionKey {
        ConnectionKey {
            pid: self.pid,
            protocol: self.protocol,
            local_ip: self.local_ip.clone(),
            local_port: self.local_port,
            remote_ip: self.remote_ip.clone(),
            remote_port: self.remote_port,
        }
    }
}

/// Graph node category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NodeType {
    Process,
    RemoteHost,
}

/// Icon hint for frontend rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NodeIcon {
    Browser,
    Ide,
    Music,
    Chat,
    Unknown,
}

/// Geolocation metadata for a remote host.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GeoInfo {
    pub country: String,
    pub country_code: String,
    pub region: String,
    pub city: String,
}

/// Threat severity level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum ThreatLevel {
    Low,
    Medium,
    High,
}

/// A node in the connection graph.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GraphNode {
    pub id: String,
    pub label: String,
    pub node_type: NodeType,
    pub icon: NodeIcon,
    pub connection_count: u32,
    pub threat_level: Option<ThreatLevel>,
    pub geo: Option<GeoInfo>,
}

/// Detailed connection info attached to graph edges.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConnectionDetail {
    pub process_name: String,
    pub pid: u32,
    pub protocol: Protocol,
    pub local_address: String,
    pub remote_address: String,
    pub port: u16,
    pub hostname: String,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub state: String,
}

/// An edge linking a process to a remote host.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GraphEdge {
    pub id: String,
    pub source: String,
    pub target: String,
    pub label: String,
    pub connection_count: u32,
    pub connections: Vec<ConnectionDetail>,
    pub suspicious: bool,
    pub threat_reasons: Vec<String>,
    pub animated: bool,
}

/// Top talker entry for sidebar stats.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TopTalker {
    pub process_name: String,
    pub connection_count: u32,
}

/// Threat warning summary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ThreatWarning {
    pub id: String,
    pub level: ThreatLevel,
    pub message: String,
    pub process_name: Option<String>,
    pub remote_host: Option<String>,
}

/// Aggregate statistics broadcast with each graph update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GraphStats {
    pub total_connections: u32,
    pub total_processes: u32,
    pub total_remote_hosts: u32,
    pub top_talkers: Vec<TopTalker>,
    pub threats: Vec<ThreatWarning>,
    pub timestamp: DateTime<Utc>,
}

/// Full graph payload sent over WebSocket.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GraphPayload {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    pub stats: GraphStats,
}

/// Historical snapshot for timeline replay.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GraphSnapshot {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub payload: GraphPayload,
}
