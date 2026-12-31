use super::support::*;

#[test]
fn extended_memory_details_render_cache_and_psi_line() {
    let mut state = TinyState::sampled();
    state.snap.details.memory = Some(xtop_addon_api::model::MemoryDetails {
        buffers: 1024 * 1024 * 1024,
        cached: 4 * 1024 * 1024 * 1024,
        memory_pressure: Some(xtop_addon_api::model::PressureSample {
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
fn extended_memory_details_hide_when_every_field_is_empty() {
    let mut state = TinyState::sampled();
    state.snap.details.memory = Some(xtop_addon_api::model::MemoryDetails::default());
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(!text.contains("cache"), "no empty cache line: {text}");
    assert!(!text.contains("psi"), "no zero psi line: {text}");
    assert!(!text.contains("zram"), "no empty zram line: {text}");
}
