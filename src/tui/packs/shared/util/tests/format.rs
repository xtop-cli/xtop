use crate::tui::packs::shared::util::{
    format_bytes_short, format_rate, format_total_cpu, format_used_free, format_used_over_total,
    format_watts,
};

#[test]
fn short_and_rate_formatting_adapt_decimals() {
    assert_eq!(format_bytes_short(93 * 1024 * 1024 * 1024), "93.0 GB");
    assert_eq!(
        format_bytes_short(93 * 1024 * 1024 * 1024 + 512 * 1024 * 1024),
        "93.5 GB"
    );
    assert_eq!(format_bytes_short(512), "512 B");
    assert_eq!(format_rate(0.0), "0 B/s");
    assert_eq!(format_rate(33.0 * 1024.0), "33.0 KB/s");
    assert_eq!(format_rate(340.0 * 1024.0), "340 KB/s");
    assert_eq!(format_rate(1.2 * 1024.0 * 1024.0), "1.20 MB/s");
}

#[test]
fn used_over_total_shares_the_larger_decimals() {
    assert_eq!(
        format_used_over_total(50 * 1024 * 1024 * 1024, 250 * 1024 * 1024 * 1024),
        "50/250 GB"
    );
    assert_eq!(
        format_used_over_total(
            7 * 1024 * 1024 * 1024 + 300 * 1024 * 1024,
            93 * 1024 * 1024 * 1024 + 800 * 1024 * 1024
        ),
        "7.3/93.8 GB"
    );
    // Different units fall back to two sized values.
    assert_eq!(
        format_used_over_total(512 * 1024 * 1024, 2 * 1024 * 1024 * 1024),
        "512 MB / 2.00 GB"
    );
}

#[test]
fn used_free_shares_decimals_and_falls_back() {
    assert_eq!(
        format_used_free(8 * 1024 * 1024 * 1024, 7 * 1024 * 1024 * 1024),
        "used 8.0 GB · free 7.0 GB"
    );
    assert_eq!(
        format_used_free(50 * 1024 * 1024 * 1024, 200 * 1024 * 1024 * 1024),
        "used 50 GB · free 200 GB"
    );
    // Different units fall back to two sized values.
    assert_eq!(
        format_used_free(512 * 1024 * 1024, 2 * 1024 * 1024 * 1024),
        "used 512 MB · free 2.00 GB"
    );
}

#[test]
fn watts_and_total_cpu_keep_their_boundary_rules() {
    assert_eq!(format_watts(38.4), "38.4");
    assert_eq!(format_watts(99.9), "99.9");
    assert_eq!(format_watts(100.0), "100");
    assert_eq!(format_watts(210.6), "211");
    assert_eq!(format_total_cpu(0.7), "0.7");
    assert_eq!(format_total_cpu(9.99), "10.0");
    assert_eq!(format_total_cpu(9.4), "9.4");
    assert_eq!(format_total_cpu(10.0), "10");
    assert_eq!(format_total_cpu(34.0), "34");
    assert_eq!(format_total_cpu(100.0), "100");
    assert_eq!(format_total_cpu(0.0), "0.0");
}
