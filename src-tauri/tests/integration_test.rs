//! Integration tests for the NetScope monitoring pipeline.

use netscope_lib::geo::locator::{CachedGeolocator, StubGeolocator};
use netscope_lib::graph::graph_builder::{GraphBuilder, NetScopeGraphBuilder};
use netscope_lib::models::{Connection, Protocol};
use netscope_lib::network::dns_resolver::CachedDnsResolver;
use netscope_lib::threat::detector::DefaultThreatDetector;

fn sample_connections() -> Vec<Connection> {
    vec![
        Connection {
            pid: 1001,
            process_name: "Google Chrome".to_string(),
            protocol: Protocol::Tcp,
            local_ip: "192.168.1.10".to_string(),
            local_port: 49152,
            remote_ip: "142.250.185.78".to_string(),
            remote_port: 443,
            state: "ESTABLISHED".to_string(),
            hostname: String::new(),
            bytes_sent: 4096,
            bytes_received: 8192,
        },
        Connection {
            pid: 2002,
            process_name: "VSCode".to_string(),
            protocol: Protocol::Tcp,
            local_ip: "192.168.1.10".to_string(),
            local_port: 49153,
            remote_ip: "140.82.121.4".to_string(),
            remote_port: 443,
            state: "ESTABLISHED".to_string(),
            hostname: String::new(),
            bytes_sent: 1024,
            bytes_received: 2048,
        },
    ]
}

#[test]
fn pipeline_builds_graph_from_connections() {
    let builder = NetScopeGraphBuilder::new(
        CachedDnsResolver::new(),
        CachedGeolocator::new(StubGeolocator),
        DefaultThreatDetector::new(),
    );

    let payload = builder.build(&sample_connections());

    assert_eq!(payload.stats.total_connections, 2);
    assert_eq!(payload.stats.total_processes, 2);
    assert!(payload.edges.len() >= 2);
    assert!(payload.nodes.iter().any(|n| n.label == "Google Chrome"));
}

#[test]
fn top_talkers_ordered_by_count() {
    let builder = NetScopeGraphBuilder::new(
        CachedDnsResolver::new(),
        CachedGeolocator::new(StubGeolocator),
        DefaultThreatDetector::new(),
    );

    let mut connections = sample_connections();
    connections.push(Connection {
        pid: 1001,
        process_name: "Google Chrome".to_string(),
        protocol: Protocol::Tcp,
        local_ip: "192.168.1.10".to_string(),
        local_port: 49154,
        remote_ip: "142.250.185.79".to_string(),
        remote_port: 443,
        state: "ESTABLISHED".to_string(),
        hostname: String::new(),
        bytes_sent: 0,
        bytes_received: 0,
    });

    let payload = builder.build(&connections);
    assert!(!payload.stats.top_talkers.is_empty());
    assert_eq!(payload.stats.top_talkers[0].process_name, "Google Chrome");
    assert_eq!(payload.stats.top_talkers[0].connection_count, 2);
}
