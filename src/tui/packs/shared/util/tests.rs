use super::*;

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

#[test]
fn truncate_is_char_safe_and_marks_cuts() {
    assert_eq!(truncate_chars("hello", 3), "he…");
    assert_eq!(truncate_chars("hello", 10), "hello");
    assert_eq!(truncate_chars("", 5), "");
    assert_eq!(truncate_chars("über", 2), "ü…");
}

#[test]
fn sanitize_replaces_wide_and_control_chars() {
    assert_eq!(sanitize_text("abc"), "abc");
    assert_eq!(sanitize_text("a日本b"), "a??b");
    assert_eq!(sanitize_text("a\nb"), "a?b");
    assert_eq!(sanitize_text("emoji🙂"), "emoji?");
}

#[test]
fn gauge_gradient_thresholds_stay_constant() {
    assert_eq!(gauge_gradient(0.0, 90.0), ROLE_GOOD);
    assert_eq!(gauge_gradient(49.9, 90.0), ROLE_GOOD);
    assert_eq!(gauge_gradient(50.0, 90.0), ROLE_WARN);
    assert_eq!(gauge_gradient(89.9, 90.0), ROLE_WARN);
    assert_eq!(gauge_gradient(90.0, 90.0), ROLE_ALERT);
    assert_eq!(gauge_gradient(90.0, 85.0), ROLE_ALERT);
}

#[test]
fn series_role_cycles_within_the_ramp() {
    assert_eq!(series_role(0), 9);
    assert_eq!(series_role(6), 15);
    assert_eq!(series_role(7), 9);
}
/// Per-slot distinct RGB (mirror of the testkit palette used by the
/// widget crates; core's own unit tests stay testkit-free).
fn palette() -> [[u8; 3]; 16] {
    let mut palette = [[120u8; 3]; 16];
    for (i, entry) in palette.iter_mut().enumerate() {
        *entry = [i as u8 * 16, i as u8 * 16, i as u8 * 16];
    }
    palette
}

fn slot_color(slot_idx: usize) -> ratatui::style::Color {
    ratatui::style::Color::Rgb(
        (slot_idx as u8) * 16,
        (slot_idx as u8) * 16,
        (slot_idx as u8) * 16,
    )
}
#[test]
fn ux8_temp_ramp_anchors_and_mapping() {
    // Anchor ordering (45 < 60 < 80) is documented on the constants.
    let palette = palette();
    // Cool clamp: exactly the good role color.
    assert_eq!(temp_color(&palette, 10.0), slot_color(2));
    // Warm anchor: exactly the warn role color.
    assert_eq!(temp_color(&palette, TEMP_WARM_C), slot_color(3));
    // Hot clamp: exactly the alert role color.
    assert_eq!(temp_color(&palette, 200.0), slot_color(1));
    // Mid-cool 52.5° is a good->warn blend (between 32 and 48).
    let mid = temp_color(&palette, 52.5);
    assert_ne!(mid, slot_color(2));
    assert_ne!(mid, slot_color(3));
}
