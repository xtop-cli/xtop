//! Non-Windows refresh cadences and TTLs: the historical values.

use std::time::Duration;

/// Unix task lists are refreshed for the kept top processes.
pub fn tasks_refresh_needed() -> bool {
    true
}

/// CPU details refresh on the default cadence on unix.
pub fn cpu_details_interval(base: Duration) -> Duration {
    base
}

/// Component temperatures refresh on the default cadence on unix.
pub fn components_interval(base: Duration) -> Duration {
    base
}

/// Snapshot routes/DNS are collected fresh on every unix snapshot.
pub fn network_meta_ttl() -> Duration {
    Duration::ZERO
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_platforms_keep_historical_cadences() {
        assert!(tasks_refresh_needed());
        let base = Duration::from_secs(2);
        assert_eq!(cpu_details_interval(base), base);
        assert_eq!(
            components_interval(Duration::from_secs(5)),
            Duration::from_secs(5)
        );
        assert!(network_meta_ttl().is_zero());
    }
}
