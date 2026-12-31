//! Column sizing and cell placement helpers for scene tables.

use xtop_addon_api::widget::Align;
use xtop_layer_api::scene::{Size, TableColumn};

/// Compute exact column widths for `total` cells.
pub(super) fn widths(columns: &[TableColumn], total: u16) -> Vec<u16> {
    let count = columns.len();
    if count == 0 {
        return Vec::new();
    }
    let total = total as i64;
    let mut sizes: Vec<i64> = columns
        .iter()
        .map(|column| match column.width {
            Some(Size::Fixed(value)) => value as i64,
            Some(Size::Percent(percent)) => total * percent.min(100) as i64 / 100,
            Some(Size::Fill) | None => -1,
        })
        .collect();
    let flex = sizes.iter().filter(|size| **size < 0).count();
    if flex > 0 {
        let used: i64 = sizes.iter().filter(|size| **size >= 0).sum();
        let remaining = (total - used).max(0);
        let share = remaining / flex as i64;
        let extra = remaining % flex as i64;
        let mut index = 0i64;
        for size in sizes.iter_mut() {
            if *size < 0 {
                *size = share + i64::from(index < extra);
                index += 1;
            }
        }
    }
    let mut sum: i64 = sizes.iter().sum();
    let mut cursor = sizes.len();
    while sum > total && cursor > 0 {
        cursor -= 1;
        if sizes[cursor] > 0 {
            let cut = sizes[cursor].min(sum - total);
            sizes[cursor] -= cut;
            sum -= cut;
        }
    }
    sizes
        .into_iter()
        .map(|size| size.clamp(0, u16::MAX as i64) as u16)
        .collect()
}

/// Truncate and align one cell text to exactly `width` characters.
pub(super) fn place(text: &str, width: u16, align: Align) -> String {
    let width = width as usize;
    if width == 0 {
        return String::new();
    }
    let chars: Vec<char> = text.chars().take(width).collect();
    let len = chars.len();
    let raw: String = chars.into_iter().collect();
    let padding = width.saturating_sub(len);
    match align {
        Align::Right => format!("{}{}", " ".repeat(padding), raw),
        Align::Center => {
            let left = padding / 2;
            format!("{}{}{}", " ".repeat(left), raw, " ".repeat(padding - left))
        }
        Align::Left => format!("{}{}", raw, " ".repeat(padding)),
    }
}
