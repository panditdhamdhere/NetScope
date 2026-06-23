//! DNS reverse resolution with TTL caching.

use anyhow::{Context, Result};
use dashmap::DashMap;
use parking_lot::Mutex;
use std::net::IpAddr;
use std::time::{Duration, Instant};

const CACHE_TTL: Duration = Duration::from_secs(300);

struct CacheEntry {
    hostname: String,
    inserted_at: Instant,
}

/// Trait for hostname resolution.
pub trait DnsResolver: Send + Sync {
    fn resolve(&self, ip: &str) -> String;
    fn resolve_batch(&self, ips: &[String]) -> Vec<String> {
        ips.iter().map(|ip| self.resolve(ip)).collect()
    }
}

/// Cached reverse DNS resolver.
pub struct CachedDnsResolver {
    cache: DashMap<String, CacheEntry>,
    in_flight: Mutex<()>,
}

impl Default for CachedDnsResolver {
    fn default() -> Self {
        Self::new()
    }
}

impl CachedDnsResolver {
    pub fn new() -> Self {
        Self {
            cache: DashMap::new(),
            in_flight: Mutex::new(()),
        }
    }

    fn lookup_ptr(ip: &str) -> Result<String> {
        let addr: IpAddr = ip.parse().context("invalid IP address")?;
        let host = dns_lookup::lookup_addr(&addr).context("reverse DNS lookup failed")?;
        Ok(host)
    }

    fn is_private_or_local(ip: &str) -> bool {
        if ip == "127.0.0.1" || ip == "::1" || ip.starts_with("fe80:") {
            return true;
        }
        if let Ok(addr) = ip.parse::<IpAddr>() {
            return match addr {
                IpAddr::V4(v4) => v4.is_private() || v4.is_loopback() || v4.is_link_local(),
                IpAddr::V6(v6) => v6.is_loopback(),
            };
        }
        false
    }
}

impl DnsResolver for CachedDnsResolver {
    fn resolve(&self, ip: &str) -> String {
        if ip.is_empty() || ip == "0.0.0.0" {
            return ip.to_string();
        }

        if Self::is_private_or_local(ip) {
            return ip.to_string();
        }

        if let Some(entry) = self.cache.get(ip) {
            if entry.inserted_at.elapsed() < CACHE_TTL {
                return entry.hostname.clone();
            }
            drop(entry);
            self.cache.remove(ip);
        }

        let _guard = self.in_flight.lock();

        if let Some(entry) = self.cache.get(ip) {
            if entry.inserted_at.elapsed() < CACHE_TTL {
                return entry.hostname.clone();
            }
        }

        let hostname = match Self::lookup_ptr(ip) {
            Ok(host) if !host.is_empty() => host,
            _ => ip.to_string(),
        };

        self.cache.insert(
            ip.to_string(),
            CacheEntry {
                hostname: hostname.clone(),
                inserted_at: Instant::now(),
            },
        );

        hostname
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_ip_returns_ip() {
        let resolver = CachedDnsResolver::new();
        assert_eq!(resolver.resolve("192.168.1.1"), "192.168.1.1");
        assert_eq!(resolver.resolve("127.0.0.1"), "127.0.0.1");
    }

    #[test]
    fn empty_ip_passthrough() {
        let resolver = CachedDnsResolver::new();
        assert_eq!(resolver.resolve(""), "");
        assert_eq!(resolver.resolve("0.0.0.0"), "0.0.0.0");
    }

    #[test]
    fn cache_hit() {
        let resolver = CachedDnsResolver::new();
        resolver.cache.insert(
            "8.8.8.8".to_string(),
            CacheEntry {
                hostname: "dns.google".to_string(),
                inserted_at: Instant::now(),
            },
        );
        assert_eq!(resolver.resolve("8.8.8.8"), "dns.google");
    }
}
