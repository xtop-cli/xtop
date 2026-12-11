use serde::{Deserialize, Serialize};

use super::{Align, Border, Dataset, Marker, Rect, Span};
use crate::core::addons::contract::widget::Color;

/// A drawing primitive with coordinates relative to the widget area.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Op {
    /// A bordered box, optionally titled.
    Block {
        rect: Rect,
        #[serde(default)]
        border: Border,
        #[serde(default)]
        title: Option<String>,
        #[serde(default)]
        fg: Option<Color>,
        #[serde(default)]
        bg: Option<Color>,
    },
    /// Styled text spans inside a rect.
    Text {
        rect: Rect,
        #[serde(default)]
        spans: Vec<Span>,
        #[serde(default)]
        align: Align,
        #[serde(default)]
        wrap: bool,
    },
    /// A horizontal gauge with a filled ratio.
    Gauge {
        rect: Rect,
        ratio: f64,
        #[serde(default)]
        label: Option<String>,
        /// Filled-bar color.
        #[serde(default)]
        fg: Option<Color>,
        /// Track/background color.
        #[serde(default)]
        bg: Option<Color>,
        #[serde(default)]
        border: Option<Border>,
    },
    /// A one-line bar with a filled ratio.
    Bar {
        rect: Rect,
        ratio: f64,
        #[serde(default)]
        label: Option<String>,
        #[serde(default)]
        fg: Option<Color>,
        #[serde(default)]
        bg: Option<Color>,
        #[serde(default)]
        border: Option<Border>,
    },
    /// A sparkline over the rect.
    Sparkline {
        rect: Rect,
        #[serde(default)]
        data: Vec<f64>,
        #[serde(default)]
        fg: Option<Color>,
        #[serde(default)]
        bg: Option<Color>,
    },
    /// A line chart with one or more datasets.
    Chart {
        rect: Rect,
        #[serde(default)]
        datasets: Vec<Dataset>,
        #[serde(default)]
        x_bounds: Option<[f64; 2]>,
        #[serde(default)]
        y_bounds: Option<[f64; 2]>,
        #[serde(default)]
        border: Option<Border>,
        #[serde(default)]
        fg: Option<Color>,
        #[serde(default)]
        bg: Option<Color>,
        #[serde(default)]
        marker: Marker,
    },
}
