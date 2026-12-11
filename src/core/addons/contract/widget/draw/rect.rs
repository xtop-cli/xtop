use serde::{Deserialize, Serialize};

/// Relative rect: `x`/`y` offset inside the widget area.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct Rect {
    #[serde(default)]
    pub x: u16,
    #[serde(default)]
    pub y: u16,
    #[serde(default)]
    pub width: u16,
    #[serde(default)]
    pub height: u16,
}

impl Rect {
    /// Build a rect from position and size.
    pub const fn new(x: u16, y: u16, width: u16, height: u16) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// The whole widget area.
    pub fn full(width: u16, height: u16) -> Self {
        Self::new(0, 0, width, height)
    }
}
