use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Theme {
    pub name: String,
    /// Explicit background color — the screen/frame background role. Files
    /// without this key (legacy format) fall back to `palette[0]`.
    pub background: [u8; 3],
    /// Explicit foreground color — the primary-text role. Files without this
    /// key (legacy format) fall back to `palette[7]`.
    pub foreground: [u8; 3],
    pub palette: [[u8; 3]; 16],
}

impl Theme {
    /// Background role: the explicit `background` key (legacy fallback:
    /// palette slot 0). Never lifted by the contrast normalizer — every other
    /// role is measured against it.
    pub fn bg(&self) -> &[u8; 3] {
        &self.background
    }

    /// Foreground role: the explicit `foreground` key (legacy fallback:
    /// palette slot 7). Guaranteed ≥ 4.5:1 contrast against the background
    /// after load-time normalization.
    pub fn fg(&self) -> &[u8; 3] {
        &self.foreground
    }

    /// Accent role: palette slot 6 — titles, key spans, selected/highlight
    /// text, overlay borders. Matches the role table in `docs/colors.md`
    /// (the same slot the widget packs use for process headers/selection).
    /// Normalized to ≥ 3.0:1 against the background at load.
    pub fn accent(&self) -> &[u8; 3] {
        &self.palette[6]
    }

    /// Dim role: palette slot 8 — separators, secondary/muted text, zebra
    /// stripe backgrounds (widgets use it for odd process rows). Matches the
    /// role table in `docs/colors.md`. Normalized at load: ≥ 3.0:1 against
    /// the background, with zebra-row text (foreground over the stripe)
    /// kept ≥ 3.0:1 — see `contrast.rs` for the trade when a palette cannot
    /// satisfy both.
    pub fn dim(&self) -> &[u8; 3] {
        &self.palette[8]
    }
}
