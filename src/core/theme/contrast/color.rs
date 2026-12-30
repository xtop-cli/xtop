/// Steps a color may travel before a lift gives up (a color moved 1/4 of the
/// remaining distance per step converges in ~10 steps; the cap only guards
/// pathological inputs).
pub(super) const MAX_STEPS: usize = 96;

/// WCAG relative luminance of an sRGB color (0.0 black .. 1.0 white).
pub(crate) fn relative_luminance(color: [u8; 3]) -> f64 {
    0.2126 * channel_linear(color[0])
        + 0.7152 * channel_linear(color[1])
        + 0.0722 * channel_linear(color[2])
}

/// WCAG contrast ratio between two colors (1.0 .. 21.0).
pub(crate) fn contrast_ratio(a: [u8; 3], b: [u8; 3]) -> f64 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

fn channel_linear(c: u8) -> f64 {
    let s = f64::from(c) / 255.0;
    if s <= 0.04045 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

/// One small step: move a color 1/4 of the way toward `target`, per channel.
/// Interpolating toward white/black keeps the hue while changing luminance —
/// the "hue-preserving lift" the role floors rely on.
pub(super) fn step_toward(color: [u8; 3], target: [u8; 3]) -> [u8; 3] {
    [
        step_channel(color[0], target[0]),
        step_channel(color[1], target[1]),
        step_channel(color[2], target[2]),
    ]
}

fn step_channel(c: u8, target: u8) -> u8 {
    let c = f64::from(c);
    let t = f64::from(target);
    (c + (t - c) / 4.0).round().clamp(0.0, 255.0) as u8
}
