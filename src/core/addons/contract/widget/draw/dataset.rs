use serde::{Deserialize, Serialize};

use crate::core::addons::contract::widget::Color;

/// One chart series; points are `[x, y]` pairs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dataset {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub points: Vec<[f64; 2]>,
    #[serde(default)]
    pub color: Option<Color>,
}
