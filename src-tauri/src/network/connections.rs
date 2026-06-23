//! Connection enumeration via netstat2.

use crate::models::{Connection, Protocol};
use crate::network::packet_monitor::TrafficMonitor;
use crate::process::process_mapper::ProcessNameResolver;
use crate::network::packet_monitor::PacketMonitor;
use crate::process::process_mapper::ProcessMapper;
use anyhow::{Context, Result};
use netstat2::{get_sockets_info, AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo, TcpState};
use std::net::IpAddr;

/// Trait for discovering active network connections.
pub trait ConnectionDiscovery: Send + Sync {
    fn discover(&self) -> Result<Vec<Connection>>;
}

/// Default connection discovery using netstat2.
pub struct NetstatDiscovery {
    process_mapper: ProcessMapper,
    packet_monitor: PacketMonitor,
}

impl NetstatDiscovery {
    pub fn new(process_mapper: ProcessMapper, packet_monitor: PacketMonitor) -> Self {
        Self {
            process_mapper,
            packet_monitor,
        }
    }
}

impl ConnectionDiscovery for NetstatDiscovery {
    fn discover(&self) -> Result<Vec<Connection>> {
        let af_flags = AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6;
        let protocol_flags = ProtocolFlags::TCP | ProtocolFlags::UDP;

        let sockets = get_sockets_info(af_flags, protocol_flags)
            .context("failed to enumerate network sockets")?;

        let mut connections = Vec::with_capacity(sockets.len());

        for socket in sockets {
            let pid = socket.associated_pids.first().copied().unwrap_or(0);
            let process_name = self
                .process_mapper
                .resolve_name(pid)
                .unwrap_or_else(|| "Unknown".to_string());

            let (protocol, local_ip, local_port, remote_ip, remote_port, state) =
                match &socket.protocol_socket_info {
                    ProtocolSocketInfo::Tcp(tcp) => {
                        if tcp.state == TcpState::Listen {
                            continue;
                        }
                        (
                            Protocol::Tcp,
                            format_ip(tcp.local_addr),
                            tcp.local_port,
                            format_ip(tcp.remote_addr),
                            tcp.remote_port,
                            format!("{:?}", tcp.state),
                        )
                    }
                    ProtocolSocketInfo::Udp(udp) => (
                        Protocol::Udp,
                        format_ip(udp.local_addr),
                        udp.local_port,
                        "0.0.0.0".to_string(),
                        0,
                        "OPEN".to_string(),
                    ),
                };

            if remote_ip == "0.0.0.0" && remote_port == 0 {
                continue;
            }

            let (bytes_sent, bytes_received) = self
                .packet_monitor
                .stats_for(pid, &local_ip, local_port, &remote_ip, remote_port);

            connections.push(Connection {
                pid,
                process_name,
                protocol,
                local_ip,
                local_port,
                remote_ip,
                remote_port,
                state,
                hostname: String::new(),
                bytes_sent,
                bytes_received,
            });
        }

        Ok(connections)
    }
}

fn format_ip(ip: IpAddr) -> String {
    match ip {
        IpAddr::V4(v4) => v4.to_string(),
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                v4.to_string()
            } else {
                v6.to_string()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_ipv4() {
        let ip: IpAddr = "192.168.1.1".parse().expect("valid ip");
        assert_eq!(format_ip(ip), "192.168.1.1");
    }

    #[test]
    fn format_ipv4_mapped_ipv6() {
        let ip: IpAddr = "::ffff:127.0.0.1".parse().expect("valid ip");
        assert_eq!(format_ip(ip), "127.0.0.1");
    }
}
