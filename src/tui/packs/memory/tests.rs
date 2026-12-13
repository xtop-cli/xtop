use crate::core::plugin_contract::model::MemoryInfo;
use crate::core::render::WidgetState;
use crate::tui::packs::memory::render;
use crate::tui::packs::testkit::*;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;
use ratatui::Terminal;
use serde_json::json;
use std::collections::VecDeque;
fn draw(term: &mut Terminal<TestBackend>, state: &dyn WidgetState, area: Rect) {
    term.draw(|frame| render(frame, state, area))
        .unwrap_or_else(|e| panic!("`memory` failed to render: {e}"));
}

#[test]
fn extended_memory_details_render_cache_and_psi_line() {
    let mut state = TinyState::sampled();
    state.snap.details.memory = Some(crate::core::plugin_contract::model::MemoryDetails {
        buffers: 1024 * 1024 * 1024,
        cached: 4 * 1024 * 1024 * 1024,
        memory_pressure: Some(crate::core::plugin_contract::model::PressureSample {
            avg10: 1.5,
            avg60: 0.5,
            avg300: 0.2,
        }),
        numa_nodes: 1,
        ..Default::default()
    });
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(text.contains("cache 5.00 GB"), "cache line: {text}");
    assert!(text.contains("psi 1.5%"), "psi line: {text}");
}

#[test]
fn memory_history_chart_paints_heat_colored_braille() {
    // A history sweeping 0 -> 100: cells below 50% of the axis are
    // good-colored, 50..84% warn, >= 85% (the mem alert threshold)
    // alert.
    let mut state = TinyState::empty();
    let mut hist = VecDeque::new();
    for t in 0..21 {
        hist.push_back((t as f64, t as f64 * 5.0));
    }
    state.mem_history = hist;
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(text.contains("⣿"), "braille glyphs drawn: {text}");
    let buf = term.backend().buffer();
    let mut good = 0;
    let mut warn = 0;
    let mut alert = 0;
    for cell in buf.content() {
        let s = cell.symbol();
        if matches!(s, "⣀" | "⣰" | "⣶" | "⣿") {
            let fg = cell.style().fg.unwrap_or_default();
            if color_eq(fg, [32, 32, 32]) {
                good += 1;
            } else if color_eq(fg, [48, 48, 48]) {
                warn += 1;
            } else if color_eq(fg, [16, 16, 16]) {
                alert += 1;
            }
        }
    }
    assert!(good > 0, "low cells are good-colored");
    assert!(warn > 0, "cells at/over 50% of the axis are warn-colored");
    assert!(
        alert > 0,
        "cells at/over the mem threshold are alert-colored"
    );
}

#[test]
fn block_charset_option_draws_block_glyphs_in_the_memory_chart() {
    // Layout-node option wins over the config value: charset "block".
    let state = TinyState::sampled().with_options(json!({ "charset": "block" }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(!text.contains('⣿'), "block charset has no braille: {text}");
    assert!(
        text.chars()
            .any(|c| matches!(c, '▁' | '▂' | '▃' | '▄' | '▅' | '▆' | '▇' | '█')),
        "block charset paints block ramp glyphs: {text}"
    );
}

#[test]
fn charset_option_falls_back_to_config_value() {
    // Config braille + a node option that is not a charset name: config
    // wins (braille glyphs appear).
    let state = TinyState::sampled().with_options(json!({ "charset": "bogus" }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    assert!(all_text(&term).contains('⣿'));
}

#[test]
fn borders_option_switches_the_frame_glyphs() {
    let state = TinyState::sampled().with_options(json!({ "borders": "rounded" }));
    let mut term = terminal(60, 10);
    draw(&mut term, &state, Rect::new(0, 0, 60, 10));
    let text = all_text(&term);
    assert!(text.contains('╭'), "rounded corners drawn: {text}");
    assert!(!text.contains('┌'), "no plain corners under rounded option");

    let state2 = TinyState::sampled().with_options(json!({ "borders": "ascii" }));
    let mut term2 = terminal(60, 10);
    draw(&mut term2, &state2, Rect::new(0, 0, 60, 10));
    assert!(all_text(&term2).contains('+'), "ascii frame drawn");
}

// -----------------------------------------------------------------------
// CPU widget
// -----------------------------------------------------------------------

#[test]
fn memory_sections_can_hide_ram_or_swap() {
    let swap_only = TinyState::sampled().with_options(json!({ "sections": ["swap"] }));
    let mut term = terminal(80, 24);
    draw(&mut term, &swap_only, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(text.contains("SWP"), "swap row drawn: {text}");
    assert!(!text.contains("RAM"), "ram hidden by sections: {text}");

    let mem_only = TinyState::sampled().with_options(json!({ "sections": ["memory"] }));
    let mut term2 = terminal(80, 24);
    draw(&mut term2, &mem_only, Rect::new(0, 0, 80, 24));
    let text2 = all_text(&term2);
    assert!(text2.contains("RAM"), "ram row drawn");
    assert!(!text2.contains("SWP"), "swap hidden by sections: {text2}");
}

#[test]
fn memory_wide_rows_keep_percent_bar_and_detail_apart() {
    let state = TinyState::sampled();
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let body = body_lines(&term);
    let ram = body
        .iter()
        .find(|l| l.contains("50%"))
        .cloned()
        .unwrap_or_default();
    assert!(ram.contains("50%"), "percent text present: {ram}");
    // UX9.6: the wide RAM row carries the used AND free amounts.
    assert!(ram.contains("used 8.0 GB"), "used amount present: {ram}");
    assert!(ram.contains("free 7.0 GB"), "free amount present: {ram}");
    let sep = ram.find('%').unwrap();
    assert!(
        ram[sep + 1..].contains('█'),
        "bar after the percent cell, no overlap: {ram}"
    );
}

#[test]
fn memory_summary_line_below_min_width() {
    let state = TinyState::sampled();
    let mut term = terminal(12, 8);
    draw(&mut term, &state, Rect::new(0, 0, 12, 8));
    let text = all_text(&term);
    assert!(text.contains("RAM"), "summary shows ram: {text}");
    assert!(text.contains("SWP"), "summary shows swap: {text}");
}

#[test]
fn memory_sections_tiny_area_does_not_panic() {
    for sections in [
        json!({ "sections": ["swap"] }),
        json!({ "sections": ["memory"] }),
        json!({ "sections": [] }),
        json!({ "sections": "bogus" }),
    ] {
        let state = TinyState::sampled().with_options(sections);
        for (w, h) in [(40, 15), (20, 10), (12, 6)] {
            let mut term = terminal(w, h);
            draw(&mut term, &state, Rect::new(0, 0, w, h));
        }
    }
}

#[test]
fn ux8_memory_history_chart_grows_with_the_box_height() {
    // A tall memory box must render a tall braille plot: the number of
    // text rows holding braille glyphs grows with the inner height.
    let mut state = TinyState::empty();
    let mut hist = VecDeque::new();
    for t in 0..40 {
        hist.push_back((t as f64, 50.0));
    }
    state.mem_history = hist;
    state.snap.memory = MemoryInfo {
        total: 16 * 1024 * 1024 * 1024,
        used: 8 * 1024 * 1024 * 1024,
        available: 8 * 1024 * 1024 * 1024,
        free: 8 * 1024 * 1024 * 1024,
        percent: 50.0,
    };
    let braille_rows = |h: u16| -> usize {
        let mut term = terminal(60, h);
        draw(&mut term, &state, Rect::new(0, 0, 60, h));
        body_lines(&term).iter().filter(|l| l.contains('⣿')).count()
    };
    let short = braille_rows(7);
    let tall = braille_rows(20);
    assert!(short >= 1, "short box keeps a visible chart");
    assert!(
        tall > short + 3,
        "chart rows grow with the box height: {short} -> {tall}"
    );
}

#[test]
fn ux8_memory_available_row_sits_between_ram_and_swap() {
    let state = TinyState::sampled(); // used 50%, available 50% of 16 GB
    let mut term = terminal(60, 12);
    draw(&mut term, &state, Rect::new(0, 0, 60, 12));
    let body = body_lines(&term);
    let find = |label: &str| body.iter().position(|l| l.starts_with(label));
    let ram = find("RAM").expect("RAM row");
    let avl = find("AVL").expect("available row");
    let swp = find("SWP").expect("swap row");
    assert!(
        avl > ram && avl < swp,
        "rows order RAM < AVL < SWP: {body:?}"
    );
    let avail_row = &body[avl];
    assert!(avail_row.contains('█'), "available bar drawn: {avail_row}");
    assert!(
        avail_row.contains("8.0/16"),
        "available detail drawn: {avail_row}"
    );

    // The `sections` option can hide the available row again.
    let hidden = TinyState::sampled().with_options(json!({ "sections": ["memory", "swap"] }));
    let mut term2 = terminal(60, 12);
    draw(&mut term2, &hidden, Rect::new(0, 0, 60, 12));
    let body2 = body_lines(&term2);
    assert!(
        !body2.iter().any(|l| l.starts_with("AVL")),
        "available hidden by sections: {body2:?}"
    );
}

#[test]
fn ux8_memory_compact_summary_keeps_all_three_sections() {
    let state = TinyState::sampled();
    let mut term = terminal(30, 8);
    draw(&mut term, &state, Rect::new(0, 0, 30, 8));
    let text = all_text(&term);
    assert!(text.contains("RAM"), "summary ram: {text}");
    assert!(text.contains("AVL"), "summary available: {text}");
    assert!(text.contains("SWP"), "summary swap: {text}");
}

// -----------------------------------------------------------------------
// UX9.6: used AND free readouts with the free braille spark
// -----------------------------------------------------------------------

#[test]
fn ux9_ram_and_swap_rows_show_used_and_free_amounts() {
    let state = TinyState::sampled(); // 16 GB, used 8, free 7, swap 2/0.25
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let body = body_lines(&term);
    let ram = body.iter().find(|l| l.starts_with("RAM")).unwrap().clone();
    assert!(ram.contains("used 8.0 GB"), "ram used amount: {ram}");
    assert!(ram.contains("free 7.0 GB"), "ram free amount: {ram}");
    let swp = body.iter().find(|l| l.starts_with("SWP")).unwrap().clone();
    assert!(swp.contains("used 256 MB"), "swap used amount: {swp}");
    assert!(swp.contains("free 1.00 GB"), "swap free amount: {swp}");
}

#[test]
fn ux9_free_share_spark_trails_the_ram_row_when_width_allows() {
    // History + wide row: braille spark of the FREE share (derived from
    // the used-percent history: 100 - used), colored by headroom.
    let mut state = TinyState::sampled();
    state.set_mem_history(&[10.0, 25.0, 40.0]);
    let mut term = terminal(100, 24);
    draw(&mut term, &state, Rect::new(0, 0, 100, 24));
    let body = body_lines(&term);
    let ram = body.iter().find(|l| l.starts_with("RAM")).unwrap().clone();
    // Free shares 90/75/60 -> braille cells ⣿ ⣶ ⣰ (high free = tall).
    assert!(
        ram.chars().any(|c| matches!(c, '⣀' | '⣰' | '⣶' | '⣿')),
        "free braille spark on the RAM row: {ram}"
    );
    assert!(
        ram.contains("⣿") && ram.contains("⣰"),
        "spark glyph heights follow the free share: {ram}"
    );
    // The spark cells take the good role while headroom is plentiful.
    let buf = term.backend().buffer();
    let mut good_cells = 0;
    for (y, line) in lines(&term).iter().enumerate() {
        if line.starts_with("│RAM") {
            for (x, ch) in line.chars().enumerate() {
                if matches!(ch, '⣀' | '⣰' | '⣶' | '⣿') {
                    let cell = buf.cell((x as u16, y as u16)).unwrap();
                    if color_eq(cell.style().fg.unwrap_or_default(), [32, 32, 32]) {
                        good_cells += 1;
                    }
                }
            }
        }
    }
    assert!(good_cells >= 2, "free spark colored in the good role");
}

#[test]
fn ux9_free_spark_turns_alert_when_the_machine_cramps() {
    // Used history near the threshold: free share tiny -> the spark
    // glyphs paint the alert role (scarcity), never green.
    let mut state = TinyState::sampled();
    state.set_mem_history(&[88.0, 91.0, 95.0]);
    let mut term = terminal(100, 24);
    draw(&mut term, &state, Rect::new(0, 0, 100, 24));
    let buf = term.backend().buffer();
    let mut alert_cells = 0;
    for (y, line) in lines(&term).iter().enumerate() {
        if line.starts_with("│RAM") {
            for (x, ch) in line.chars().enumerate() {
                if matches!(ch, '⣀' | '⣰' | '⣶' | '⣿') {
                    let cell = buf.cell((x as u16, y as u16)).unwrap();
                    if color_eq(cell.style().fg.unwrap_or_default(), [16, 16, 16]) {
                        alert_cells += 1;
                    }
                }
            }
        }
    }
    assert!(alert_cells >= 2, "cramped memory paints alert spark cells");
}

#[test]
fn ux9_free_spark_absent_without_history_or_on_narrow_rows() {
    // No memory history: no spark glyphs, the detail keeps showing.
    let mut state = TinyState::empty();
    state.snap.memory = MemoryInfo {
        total: 16 * 1024 * 1024 * 1024,
        used: 8 * 1024 * 1024 * 1024,
        available: 8 * 1024 * 1024 * 1024,
        free: 7 * 1024 * 1024 * 1024,
        percent: 50.0,
    };
    let mut term = terminal(100, 24);
    draw(&mut term, &state, Rect::new(0, 0, 100, 24));
    let body = body_lines(&term);
    let ram = body.iter().find(|l| l.starts_with("RAM")).unwrap().clone();
    assert!(ram.contains("free 7.0 GB"), "amounts still shown: {ram}");
    assert!(
        !ram.contains('⣿') && !ram.contains('⣰') && !ram.contains('⣶') && !ram.contains('⣀'),
        "no fabricated spark without a history: {ram}"
    );

    // Narrow row: bar only, no detail, no spark (never wraps).
    let mut state2 = TinyState::sampled();
    state2.set_mem_history(&[50.0, 60.0]);
    let mut term2 = terminal(30, 8);
    draw(&mut term2, &state2, Rect::new(0, 0, 30, 8));
    for l in body_lines(&term2) {
        assert!(l.chars().count() <= 28, "single logical line: {l}");
    }
}

#[test]
fn extended_memory_details_hide_when_every_field_is_empty() {
    let mut state = TinyState::sampled();
    state.snap.details.memory = Some(crate::core::plugin_contract::model::MemoryDetails::default());
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(!text.contains("cache"), "no empty cache line: {text}");
    assert!(!text.contains("psi"), "no zero psi line: {text}");
    assert!(!text.contains("zram"), "no empty zram line: {text}");
}
