//! Builds aggregated graph nodes and edges from connections.

use crate::geo::locator::Geolocator;
use crate::models::{
    Connection, ConnectionDetail, GraphEdge, GraphNode, GraphPayload, GraphStats, NodeIcon,
    NodeType, TopTalker,
};
use crate::network::dns_resolver::DnsResolver;
use crate::threat::detector::ThreatDetector;
use chrono::Utc;
use std::collections::{HashMap, HashSet};

/// Trait for constructing graph payloads from raw connections.
pub trait GraphBuilder: Send + Sync {
    fn build(&self, connections: &[Connection]) -> GraphPayload;
}

/// Default graph builder with DNS enrichment and threat analysis.
pub struct NetScopeGraphBuilder<D, G, T> {
    dns: D,
    geo: G,
    threat: T,
}

impl<D, G, T> NetScopeGraphBuilder<D, G, T> {
    pub fn new(dns: D, geo: G, threat: T) -> Self {
        Self { dns, geo, threat }
    }
}

impl<D: DnsResolver, G: Geolocator, T: ThreatDetector> GraphBuilder
    for NetScopeGraphBuilder<D, G, T>
{
    fn build(&self, connections: &[Connection]) -> GraphPayload {
        let enriched: Vec<Connection> = connections
            .iter()
            .map(|conn| {
                let mut c = conn.clone();
                c.hostname = self.dns.resolve(&conn.remote_ip);
                c
            })
            .collect();

        let threat_result = self.threat.analyze(&enriched);

        let mut process_nodes: HashMap<String, GraphNode> = HashMap::new();
        let mut host_nodes: HashMap<String, GraphNode> = HashMap::new();
        let mut edges: HashMap<String, GraphEdge> = HashMap::new();
        let mut process_counts: HashMap<String, u32> = HashMap::new();

        for conn in &enriched {
            let process_id = format!("process:{}", conn.process_name);
            let host_label = simplify_hostname(&conn.hostname);
            let host_id = format!("host:{}", host_label);

            *process_counts.entry(conn.process_name.clone()).or_insert(0) += 1;

            process_nodes
                .entry(process_id.clone())
                .or_insert_with(|| GraphNode {
                    id: process_id.clone(),
                    label: conn.process_name.clone(),
                    node_type: NodeType::Process,
                    icon: classify_process_icon(&conn.process_name),
                    connection_count: 0,
                    threat_level: None,
                    geo: None,
                })
                .connection_count += 1;

            let geo = self.geo.locate(&conn.remote_ip);
            let host_threat = threat_result.host_levels.get(&host_label).copied();

            host_nodes
                .entry(host_id.clone())
                .or_insert_with(|| GraphNode {
                    id: host_id.clone(),
                    label: host_label.clone(),
                    node_type: NodeType::RemoteHost,
                    icon: NodeIcon::Unknown,
                    connection_count: 0,
                    threat_level: host_threat,
                    geo: geo.clone(),
                })
                .connection_count += 1;

            let edge_id = format!("{process_id}->{host_id}");
            let detail = ConnectionDetail {
                process_name: conn.process_name.clone(),
                pid: conn.pid,
                protocol: conn.protocol,
                local_address: format!("{}:{}", conn.local_ip, conn.local_port),
                remote_address: format!("{}:{}", conn.remote_ip, conn.remote_port),
                port: conn.remote_port,
                hostname: conn.hostname.clone(),
                bytes_sent: conn.bytes_sent,
                bytes_received: conn.bytes_received,
                state: conn.state.clone(),
            };

            let edge = edges.entry(edge_id.clone()).or_insert_with(|| GraphEdge {
                id: edge_id,
                source: process_id.clone(),
                target: host_id.clone(),
                label: format!("{} conn", conn.protocol),
                connection_count: 0,
                connections: Vec::new(),
                suspicious: false,
                threat_reasons: Vec::new(),
                animated: true,
            });

            edge.connection_count += 1;
            edge.connections.push(detail);
            edge.label = format!("{} connections", edge.connection_count);
        }

        for (process_name, level) in &threat_result.process_levels {
            let id = format!("process:{process_name}");
            if let Some(node) = process_nodes.get_mut(&id) {
                node.threat_level = Some(*level);
            }
        }

        for edge in edges.values_mut() {
            if let Some(reasons) = threat_result.edge_reasons.get(&edge.id) {
                edge.suspicious = !reasons.is_empty();
                edge.threat_reasons = reasons.clone();
            }
        }

        let mut top_talkers: Vec<TopTalker> = process_counts
            .into_iter()
            .map(|(process_name, connection_count)| TopTalker {
                process_name,
                connection_count,
            })
            .collect();
        top_talkers.sort_by(|a, b| b.connection_count.cmp(&a.connection_count));
        top_talkers.truncate(10);

        let process_set: HashSet<_> = process_nodes.keys().cloned().collect();
        let host_set: HashSet<_> = host_nodes.keys().cloned().collect();

        GraphPayload {
            nodes: process_nodes
                .into_values()
                .chain(host_nodes.into_values())
                .collect(),
            edges: edges.into_values().collect(),
            stats: GraphStats {
                total_connections: enriched.len() as u32,
                total_processes: process_set.len() as u32,
                total_remote_hosts: host_set.len() as u32,
                top_talkers,
                threats: threat_result.warnings,
                timestamp: Utc::now(),
            },
        }
    }
}

fn simplify_hostname(hostname: &str) -> String {
    if hostname.parse::<std::net::IpAddr>().is_ok() {
        return hostname.to_string();
    }
    hostname
        .split('.')
        .rev()
        .take(2)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join(".")
}

fn classify_process_icon(name: &str) -> NodeIcon {
    let lower = name.to_lowercase();
    if lower.contains("chrome")
        || lower.contains("firefox")
        || lower.contains("safari")
        || lower.contains("edge")
        || lower.contains("brave")
    {
        NodeIcon::Browser
    } else if lower.contains("code")
        || lower.contains("cursor")
        || lower.contains("idea")
        || lower.contains("vim")
        || lower.contains("nvim")
    {
        NodeIcon::Ide
    } else if lower.contains("spotify") || lower.contains("music") || lower.contains("itunes") {
        NodeIcon::Music
    } else if lower.contains("discord")
        || lower.contains("slack")
        || lower.contains("teams")
        || lower.contains("telegram")
    {
        NodeIcon::Chat
    } else {
        NodeIcon::Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::locator::StubGeolocator;
    use crate::models::Protocol;
    use crate::network::dns_resolver::CachedDnsResolver;
    use crate::threat::detector::DefaultThreatDetector;

    fn sample_connection() -> Connection {
        Connection {
            pid: 100,
            process_name: "Google Chrome".to_string(),
            protocol: Protocol::Tcp,
            local_ip: "192.168.1.5".to_string(),
            local_port: 54321,
            remote_ip: "142.250.185.78".to_string(),
            remote_port: 443,
            state: "ESTABLISHED".to_string(),
            hostname: "google.com".to_string(),
            bytes_sent: 1000,
            bytes_received: 2000,
        }
    }

    #[test]
    fn builds_process_and_host_nodes() {
        let builder = NetScopeGraphBuilder::new(
            CachedDnsResolver::new(),
            StubGeolocator,
            DefaultThreatDetector::new(),
        );
        let payload = builder.build(&[sample_connection()]);
        assert_eq!(payload.nodes.len(), 2);
        assert_eq!(payload.edges.len(), 1);
        assert_eq!(payload.stats.total_connections, 1);
    }

    #[test]
    fn simplify_hostname_strips_subdomains() {
        assert_eq!(simplify_hostname("www.google.com"), "google.com");
        assert_eq!(simplify_hostname("8.8.8.8"), "8.8.8.8");
    }
}
