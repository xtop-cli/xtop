use super::super::{border_for, WidgetBorders, ASCII_BORDER};

#[test]
fn border_for_maps_every_variant_to_its_set() {
    use ratatui::symbols::border::{DOUBLE, PLAIN, ROUNDED};

    // `Native` is the standard box-drawing frame ratatui draws by
    // default (`PLAIN` since 0.29; `EMPTY` is the blank-space set).
    assert_eq!(border_for(WidgetBorders::Native), PLAIN);
    assert_eq!(border_for(WidgetBorders::Rounded), ROUNDED);
    assert_eq!(border_for(WidgetBorders::Double), DOUBLE);
    assert_eq!(border_for(WidgetBorders::Plain), ASCII_BORDER);
    assert_eq!(border_for(WidgetBorders::Ascii), ASCII_BORDER);
}

#[test]
fn ascii_border_uses_plus_dash_pipe() {
    assert_eq!(border_for(WidgetBorders::Plain), ASCII_BORDER);
    assert_eq!(ASCII_BORDER.top_left, "+");
    assert_eq!(ASCII_BORDER.top_right, "+");
    assert_eq!(ASCII_BORDER.bottom_left, "+");
    assert_eq!(ASCII_BORDER.bottom_right, "+");
    assert_eq!(ASCII_BORDER.vertical_left, "|");
    assert_eq!(ASCII_BORDER.vertical_right, "|");
    assert_eq!(ASCII_BORDER.horizontal_top, "-");
    assert_eq!(ASCII_BORDER.horizontal_bottom, "-");
}
