//! Threat detection rules for suspicious network activity.

use crate::models::{Connection, ThreatLevel, ThreatWarning};
use parking_lot::Mutex;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

/// Result of threat analysis pass.
#[derive(Debug, Default)]
pub struct ThreatAnalysis {
    pub warnings: Vec<ThreatWarning>,
    pub process_levels: HashMap<String, ThreatLevel>,
    pub host_levels: HashMap<String, ThreatLevel>,
    pub edge_reasons: HashMap<String, Vec<String>>,
}

/// Trait for analyzing connections for suspicious patterns.
pub trait ThreatDetector: Send + Sync {
    fn analyze(&self, connections: &[Connection]) -> ThreatAnalysis;
}

/// Default rule-based threat detector.
pub struct DefaultThreatDetector {
    tor_exit_nodes: HashSet<String>,
    previous_counts: Mutex<HashMap<String, u32>>,
    unusual_countries: HashSet<String>,
}

impl Default for DefaultThreatDetector {
    fn default() -> Self {
        Self::new()
    }
}

impl DefaultThreatDetector {
    pub fn new() -> Self {
        let tor_exit_nodes: HashSet<String> = [
            "185.220.101.1",
            "185.220.101.2",
            "185.220.101.3",
            "199.249.230.72",
            "23.129.64.130",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();

        let unusual_countries: HashSet<String> = ["KP", "IR", "SY", "CU"]
            .iter()
            .map(|s| s.to_string())
            .collect();

        Self {
            tor_exit_nodes,
            previous_counts: Mutex::new(HashMap::new()),
            unusual_countries,
        }
    }

    fn host_label(hostname: &str) -> String {
        if hostname.parse::<std::net::IpAddr>().is_ok() {
            hostname.to_string()
        } else {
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
    }
}

impl ThreatDetector for DefaultThreatDetector {
    fn analyze(&self, connections: &[Connection]) -> ThreatAnalysis {
        let mut analysis = ThreatAnalysis::default();
        let mut process_conn_counts: HashMap<String, u32> = HashMap::new();
        let mut edge_reasons: HashMap<String, Vec<String>> = HashMap::new();

        for conn in connections {
            *process_conn_counts
                .entry(conn.process_name.clone())
                .or_insert(0) += 1;

            let host = Self::host_label(&conn.hostname);
            let edge_id = format!("process:{}->host:{}", conn.process_name, host);
            let mut reasons = Vec::new();

            if self.tor_exit_nodes.contains(&conn.remote_ip) {
                reasons.push("Connection to known TOR exit node".to_string());
                analysis
                    .host_levels
                    .entry(host.clone())
                    .and_modify(|l| *l = ThreatLevel::High)
                    .or_insert(ThreatLevel::High);
            }

            for code in &self.unusual_countries {
                if conn.hostname.ends_with(&format!(".{code}").to_lowercase())
                    || conn.hostname.contains(&format!(".{code}.").to_lowercase())
                {
                    reasons.push(format!("Connection to unusual region (.{code})"));
                    analysis
                        .host_levels
                        .entry(host.clone())
                        .or_insert(ThreatLevel::Medium);
                }
            }

            if conn.remote_port == 9050 || conn.remote_port == 9150 {
                reasons.push("Connection to TOR proxy port".to_string());
            }

            if !reasons.is_empty() {
                edge_reasons.insert(edge_id, reasons);
            }
        }

        for (process, count) in &process_conn_counts {
            if *count > 200 {
                analysis.warnings.push(ThreatWarning {
                    id: Uuid::new_v4().to_string(),
                    level: ThreatLevel::Medium,
                    message: format!("Excessive outbound connections ({count})"),
                    process_name: Some(process.clone()),
                    remote_host: None,
                });
                analysis
                    .process_levels
                    .entry(process.clone())
                    .or_insert(ThreatLevel::Medium);
            }
        }

        {
            let mut previous = self.previous_counts.lock();
            for (process, count) in &process_conn_counts {
                if let Some(prev) = previous.get(process) {
                    if *count > prev.saturating_mul(3) && *count > 20 {
                        analysis.warnings.push(ThreatWarning {
                            id: Uuid::new_v4().to_string(),
                            level: ThreatLevel::High,
                            message: format!(
                                "Rapid connection spike: {prev} -> {count} connections"
                            ),
                            process_name: Some(process.clone()),
                            remote_host: None,
                        });
                        analysis
                            .process_levels
                            .entry(process.clone())
                            .or_insert(ThreatLevel::High);
                    }
                }
                previous.insert(process.clone(), *count);
            }
        }

        analysis.edge_reasons = edge_reasons;
        analysis
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Protocol;

    #[test]
    fn detects_tor_exit_node() {
        let detector = DefaultThreatDetector::new();
        let conn = Connection {
            pid: 1,
            process_name: "Test".to_string(),
            protocol: Protocol::Tcp,
            local_ip: "10.0.0.1".to_string(),
            local_port: 1234,
            remote_ip: "185.220.101.1".to_string(),
            remote_port: 443,
            state: "ESTABLISHED".to_string(),
            hostname: "185.220.101.1".to_string(),
            bytes_sent: 0,
            bytes_received: 0,
        };
        let result = detector.analyze(&[conn]);
        assert!(!result.host_levels.is_empty());
    }

    #[test]
    fn detects_excessive_connections() {
        let detector = DefaultThreatDetector::new();
        let connections: Vec<Connection> = (0..250)
            .map(|i| Connection {
                pid: 1,
                process_name: "Chrome".to_string(),
                protocol: Protocol::Tcp,
                local_ip: "10.0.0.1".to_string(),
                local_port: 1000 + i,
                remote_ip: format!("1.2.3.{}", i % 255),
                remote_port: 443,
                state: "ESTABLISHED".to_string(),
                hostname: format!("host{i}.example.com"),
                bytes_sent: 0,
                bytes_received: 0,
            })
            .collect();
        let result = detector.analyze(&connections);
        assert!(result.warnings.iter().any(|w| w.message.contains("Excessive")));
    }
}
