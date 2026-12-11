use serde::{Deserialize, Serialize};

/// One rendered frame sent to an effect addon with the `frame` method.
///
/// Coordinates are relative to the frame origin: valid `x` is `0..width` and
/// valid `y` is `0..height`. `elapsed_ms` counts from effect start.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EffectFrame {
    pub width: u16,
    pub height: u16,
    pub elapsed_ms: u64,
    #[serde(default)]
    pub cells: Vec<EffectCell>,
}

/// One cell in an effect frame or effect patch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EffectCell {
    pub x: u16,
    pub y: u16,
    pub symbol: String,
    #[serde(default)]
    pub fg: Option<EffectColor>,
    #[serde(default)]
    pub bg: Option<EffectColor>,
    #[serde(default)]
    pub modifiers: Vec<String>,
}

/// Cell color in the effect frame protocol.
///
/// Serde uses the external-tagged snake_case form:
/// `"reset"`, `{"indexed":5}` and `{"rgb":[255,0,0]}`. A `None` color in a
/// [`EffectCell`] leaves the target cell color unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EffectColor {
    Reset,
    Indexed(u8),
    Rgb(u8, u8, u8),
}

/// Cells to overwrite after a `frame` request; an empty list means no change.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EffectPatch {
    #[serde(default)]
    pub cells: Vec<EffectCell>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell() -> EffectCell {
        EffectCell {
            x: 2,
            y: 1,
            symbol: "x".to_string(),
            fg: Some(EffectColor::Indexed(5)),
            bg: Some(EffectColor::Rgb(1, 2, 3)),
            modifiers: vec!["Bold".to_string()],
        }
    }

    #[test]
    fn effect_color_wire_form_is_external_snake_case() {
        assert_eq!(
            serde_json::to_string(&EffectColor::Reset).unwrap(),
            "\"reset\""
        );
        assert_eq!(
            serde_json::to_string(&EffectColor::Indexed(5)).unwrap(),
            "{\"indexed\":5}"
        );
        assert_eq!(
            serde_json::to_string(&EffectColor::Rgb(255, 0, 1)).unwrap(),
            "{\"rgb\":[255,0,1]}"
        );
    }

    #[test]
    fn frame_and_patch_round_trip() {
        let frame = EffectFrame {
            width: 4,
            height: 2,
            elapsed_ms: 33,
            cells: vec![cell()],
        };
        let json = serde_json::to_string(&frame).unwrap();
        assert_eq!(serde_json::from_str::<EffectFrame>(&json).unwrap(), frame);
        let patch = EffectPatch {
            cells: vec![cell()],
        };
        let json = serde_json::to_string(&patch).unwrap();
        assert_eq!(serde_json::from_str::<EffectPatch>(&json).unwrap(), patch);
        assert!(EffectPatch::default().cells.is_empty());
    }
}
