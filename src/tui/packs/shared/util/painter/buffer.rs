//! The direct-buffer painter.
// ---------------------------------------------------------------------------
// Direct-buffer painter (charts and fixed-column rows)
// ---------------------------------------------------------------------------

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

/// A tiny direct-buffer canvas used by the chart engine and the fixed-column
/// row widgets (cpu/memory/network/storage/processes). Cell coordinates are
/// absolute (the same space the widget `Rect`s live in); writes outside the
/// terminal buffer are dropped.
pub struct Painter<'a> {
    buf: &'a mut Buffer,
}

impl<'a> Painter<'a> {
    pub fn new(buf: &'a mut Buffer) -> Self {
        Self { buf }
    }

    /// Paint one cell. `style` is applied on top of whatever the cell held.
    pub fn put(&mut self, x: u16, y: u16, ch: char, style: Style) {
        let Some(cell) = self.buf.cell_mut((x, y)) else {
            return;
        };
        let mut slot = [0u8; 4];
        cell.set_symbol(ch.encode_utf8(&mut slot));
        cell.set_style(style);
    }

    /// Write a string left-to-right starting at `(x0, y)`. Only width-1
    /// glyphs are expected (generated labels); the string is clipped at the
    /// buffer edge. Returns the column just past the last written char.
    pub fn text(&mut self, x0: u16, y: u16, text: &str, style: Style) -> u16 {
        let mut x = x0;
        for ch in text.chars() {
            if x >= self.buf.area.width {
                break;
            }
            self.put(x, y, ch, style);
            x += 1;
        }
        x
    }

    /// Paint the full background style of `area` (fills empty cells so zebra
    /// and selection rows cover the whole row width).
    pub fn fill(&mut self, area: Rect, style: Style) {
        let area = area.intersection(self.buf.area);
        if area.is_empty() {
            return;
        }
        for y in area.y..area.y + area.height {
            for x in area.x..area.x + area.width {
                self.put(x, y, ' ', style);
            }
        }
    }
}
