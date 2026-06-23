//! Optional geolocation for remote IP addresses.

use crate::models::GeoInfo;
use dashmap::DashMap;
use std::net::IpAddr;

/// Trait for resolving geographic metadata from IP addresses.
pub trait Geolocator: Send + Sync {
    fn locate(&self, ip: &str) -> Option<GeoInfo>;
}

/// Lightweight geolocator using well-known IP range heuristics.
///
/// For production deployments, swap with a MaxMind GeoIP2 database provider.
pub struct StubGeolocator;

impl Geolocator for StubGeolocator {
    fn locate(&self, ip: &str) -> Option<GeoInfo> {
        let addr: IpAddr = ip.parse().ok()?;
        match addr {
            IpAddr::V4(v4) if v4.is_private() || v4.is_loopback() => None,
            IpAddr::V6(v6) if v6.is_loopback() => None,
            IpAddr::V4(v4) => guess_from_ipv4(v4),
            _ => None,
        }
    }
}

fn guess_from_ipv4(ip: std::net::Ipv4Addr) -> Option<GeoInfo> {
    let octets = ip.octets();
    // Google DNS / Google services range heuristic
    if octets[0] == 142 && octets[1] == 250 {
        return Some(GeoInfo {
            country: "United States".to_string(),
            country_code: "US".to_string(),
            region: "California".to_string(),
            city: "Mountain View".to_string(),
        });
    }
    if octets[0] == 13 || octets[0] == 52 {
        return Some(GeoInfo {
            country: "United States".to_string(),
            country_code: "US".to_string(),
            region: "Virginia".to_string(),
            city: "Ashburn".to_string(),
        });
    }
    None
}

/// Cached wrapper around any geolocator implementation.
pub struct CachedGeolocator<G: Geolocator> {
    inner: G,
    cache: DashMap<String, GeoInfo>,
}

impl<G: Geolocator> CachedGeolocator<G> {
    pub fn new(inner: G) -> Self {
        Self {
            inner,
            cache: DashMap::new(),
        }
    }
}

impl<G: Geolocator> Geolocator for CachedGeolocator<G> {
    fn locate(&self, ip: &str) -> Option<GeoInfo> {
        if let Some(entry) = self.cache.get(ip) {
            return Some(entry.clone());
        }
        let geo = self.inner.locate(ip)?;
        self.cache.insert(ip.to_string(), geo.clone());
        Some(geo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_ip_returns_none() {
        assert!(StubGeolocator.locate("192.168.1.1").is_none());
    }

    #[test]
    fn google_range_guess() {
        let geo = StubGeolocator.locate("142.250.185.78").expect("geo");
        assert_eq!(geo.country_code, "US");
    }
}
