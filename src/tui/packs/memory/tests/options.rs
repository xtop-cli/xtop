use super::support::*;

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
fn ux8_memory_compact_summary_keeps_all_three_sections() {
    let state = TinyState::sampled();
    let mut term = terminal(30, 8);
    draw(&mut term, &state, Rect::new(0, 0, 30, 8));
    let text = all_text(&term);
    assert!(text.contains("RAM"), "summary ram: {text}");
    assert!(text.contains("AVL"), "summary available: {text}");
    assert!(text.contains("SWP"), "summary swap: {text}");
}
