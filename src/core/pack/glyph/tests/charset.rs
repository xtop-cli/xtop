use super::super::{marker_for, ChartCharset, WidgetBorders};

#[test]
fn marker_for_maps_every_variant_to_its_marker() {
    use ratatui::symbols::Marker;

    assert_eq!(marker_for(ChartCharset::Braille), Marker::Braille);
    assert_eq!(marker_for(ChartCharset::Dot), Marker::Dot);
    assert_eq!(marker_for(ChartCharset::Block), Marker::Block);
    assert_eq!(marker_for(ChartCharset::HalfBlock), Marker::HalfBlock);
    assert_eq!(marker_for(ChartCharset::Bar), Marker::Bar);
}

#[test]
fn enum_names_round_trip_as_snake_case() {
    let json = serde_json::to_string(&ChartCharset::HalfBlock).unwrap();
    assert_eq!(json, r#""half_block""#);
    assert_eq!(
        serde_json::from_str::<ChartCharset>(&json).unwrap(),
        ChartCharset::HalfBlock
    );

    let json = serde_json::to_string(&WidgetBorders::Plain).unwrap();
    assert_eq!(json, r#""plain""#);
    assert_eq!(
        serde_json::from_str::<WidgetBorders>(&json).unwrap(),
        WidgetBorders::Plain
    );
}

#[test]
fn every_variant_round_trips() {
    for charset in [
        ChartCharset::Braille,
        ChartCharset::Dot,
        ChartCharset::Block,
        ChartCharset::HalfBlock,
        ChartCharset::Bar,
    ] {
        let json = serde_json::to_string(&charset).unwrap();
        assert_eq!(
            serde_json::from_str::<ChartCharset>(&json).unwrap(),
            charset
        );
    }
    for borders in [
        WidgetBorders::Native,
        WidgetBorders::Rounded,
        WidgetBorders::Double,
        WidgetBorders::Plain,
        WidgetBorders::Ascii,
    ] {
        let json = serde_json::to_string(&borders).unwrap();
        assert_eq!(
            serde_json::from_str::<WidgetBorders>(&json).unwrap(),
            borders
        );
    }
}
