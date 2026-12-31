use super::super::to_color;

#[test]
fn to_color_preserves_the_rgb_triple() {
    assert_eq!(
        to_color([0x12, 0x34, 0xab]),
        ratatui::style::Color::Rgb(0x12, 0x34, 0xab)
    );
    assert_eq!(
        to_color([0x00, 0x80, 0xff]),
        ratatui::style::Color::Rgb(0, 128, 255)
    );
}
