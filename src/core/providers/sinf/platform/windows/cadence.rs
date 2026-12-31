//! Windows refresh cadences and TTLs.
//!
//! Windows sinf calls are expensive (WMI thermal zone, power-scheme and
//! frequency queries, DNS lookup) while the data changes slowly, and thread
//! lists are unix-only, so the same values refresh on a slower cadence here.

use std::time::Duration;

/// Thread lists are refreshed on unix only; Windows thread counts ride on
/// each process refresh.
pub fn tasks_refresh_needed() -> bool {
    false
}

/// CPU details (WMI thermal zone, power-scheme/frequency queries) cost
/// ~10 ms per call on Windows, so they refresh every 5 s instead of 2 s.
pub fn cpu_details_interval(base: Duration) -> Duration {
    base * 5 / 2
}

/// Windows component refresh re-queries WMI (~9 ms even with no sensor);
/// the ACPI temperature also arrives through `cpu_details`, so 30 s is safe.
pub fn components_interval(base: Duration) -> Duration {
    base * 6
}

/// `Networks::dns_servers()` costs ~2.5-9 ms per call on Windows while routes
/// and DNS change rarely; snapshot metadata is cached for 15 s.
pub fn network_meta_ttl() -> Duration {
    Duration::from_secs(15)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_cadences_are_relaxed() {
        assert!(!tasks_refresh_needed());
        assert_eq!(
            cpu_details_interval(Duration::from_secs(2)),
            Duration::from_secs(5)
        );
        assert_eq!(
            components_interval(Duration::from_secs(5)),
            Duration::from_secs(30)
        );
        assert_eq!(network_meta_ttl(), Duration::from_secs(15));
    }
}
