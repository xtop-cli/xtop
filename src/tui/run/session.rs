use std::time::{Duration, Instant};

use crate::bootstrap::initialize_state;
use crate::core::config::{config_dir, load_config};
use crate::tui::effects::EffectHost;
use crate::tui::{screen, terminal};
use crossterm::event;
use ratatui::layout::Rect;

use super::events;
use super::sync::sync_external_state;

pub(super) fn run_session(
    terminal: &mut terminal::Tui,
    layer_override: Option<String>,
) -> anyhow::Result<()> {
    let cfg_dir = config_dir();
    let mut state = initialize_state(&cfg_dir)?;

    // Frame effects read the persisted `effect` key once at startup (same
    // config file `initialize_state` already loaded). The host is an idle
    // no-op unless an installed effect addon matches the configured name.
    let mut effect_requested = load_config().effect.clone();
    let mut effect_host = EffectHost::from_config(effect_requested.as_deref());

    let selected_layer = layer_override.unwrap_or_else(|| load_config().layer.clone());
    if !crate::core::layers::is_system(&selected_layer) {
        if let Some(installed) = crate::core::layers::find(&selected_layer) {
            return crate::tui::layers::run_layer_session(terminal, &mut state, &installed);
        }
        eprintln!("[xtop] active layer '{selected_layer}' is not installed; using 'system'");
    }

    // Sample once before the first frame so the UI never shows an empty
    // snapshot and every widget shares the same per-tick data.
    state.on_tick();
    let mut last_tick = Instant::now();
    let mut frame_area = Rect::default();

    loop {
        if state.effect != effect_requested {
            effect_requested = state.effect.clone();
            effect_host = EffectHost::from_config(effect_requested.as_deref());
        }
        state.expire_notice();

        let tick_rate = Duration::from_millis(state.update_interval_ms.max(100));
        terminal.draw(|f| {
            frame_area = f.area();
            screen::render(f, &mut state);
            // Effects transform the fully rendered frame (after layout,
            // before flush) by the installed effect addon.
            effect_host.apply(f.buffer_mut());
        })?;

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_default();

        if event::poll(timeout)? {
            events::dispatch(&mut state, event::read()?, frame_area);
        }

        if last_tick.elapsed() >= tick_rate {
            state.on_tick();
            sync_external_state(&mut state);
            last_tick = Instant::now();
        }

        if state.should_quit {
            break;
        }
    }

    // Disable plugins on shutdown.
    let _ = state.with_plugin_manager_mut(|mgr, this| {
        mgr.disable_all(this);
    });

    Ok(())
}
