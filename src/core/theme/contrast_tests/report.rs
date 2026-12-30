use crate::core::theme::contrast::normalize;

use super::support::{fmt_rgb, parse, shipped_themes};

#[test]
fn normalization_delta_report() {
    // Informational (silent unless --nocapture): one line per shipped
    // theme with the runtime (normalized) role colors, for the docs and
    // the milestone report. Values are pinned by the engine tests above.
    for (name, source) in shipped_themes() {
        let mut theme = parse(&source);
        normalize(&mut theme);
        eprintln!(
            "{name}: bg={} fg={} accent={} dim={} slots13={} {} {} {} {} {} {}",
            fmt_rgb(theme.background),
            fmt_rgb(theme.foreground),
            fmt_rgb(theme.palette[6]),
            fmt_rgb(theme.palette[8]),
            fmt_rgb(theme.palette[1]),
            fmt_rgb(theme.palette[2]),
            fmt_rgb(theme.palette[4]),
            fmt_rgb(theme.palette[5]),
            fmt_rgb(theme.palette[7]),
            fmt_rgb(theme.palette[9]),
            fmt_rgb(theme.palette[15]),
        );
    }
}
