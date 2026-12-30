use ratatui::buffer::Buffer;
use ratatui::style::Modifier;

use xtop_addon_api::EffectPatch;

use super::color::ratatui_color;
use super::modifier::ratatui_modifier;

/// Overwrite the cells named by a patch; skipped cells stay untouched.
pub(crate) fn apply_patch(buffer: &mut Buffer, patch: &EffectPatch) {
    let width = buffer.area.width as usize;
    let height = buffer.area.height as usize;
    for cell in &patch.cells {
        if cell.x as usize >= width || cell.y as usize >= height {
            continue;
        }
        let Some(target) = buffer
            .content
            .get_mut(cell.y as usize * width + cell.x as usize)
        else {
            continue;
        };
        target.set_symbol(&cell.symbol);
        if let Some(fg) = cell.fg {
            target.fg = ratatui_color(fg);
        }
        if let Some(bg) = cell.bg {
            target.bg = ratatui_color(bg);
        }
        target.modifier = cell
            .modifiers
            .iter()
            .fold(Modifier::empty(), |acc, name| acc | ratatui_modifier(name));
    }
}
