//! Layer TUI session loop.

mod frame;
mod keys;
mod setup;

use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyEventKind};
use ratatui::layout::Rect;
use xtop_layer_api::{scene::Scene, LayerState};

use crate::core::layers::{self, InstalledLayer, RenderInput};
use crate::core::state::AppState;
use crate::tui::terminal;

pub(crate) fn run_layer_session(
    terminal: &mut terminal::Tui,
    state: &mut AppState,
    installed: &InstalledLayer,
) -> anyhow::Result<()> {
    let (mut session, description) = setup::connect(installed).map_err(anyhow::Error::msg)?;
    let mut layer_state = LayerState::default();
    let mut scene = Scene::default();
    let mut notice: Option<String> = None;
    let mut show_help = false;
    let mut tick = 0u64;
    let mut last_tick = Instant::now();
    let mut frame_area = Rect::default();

    loop {
        terminal.draw(|f| {
            frame_area = f.area();
            frame::draw(
                f,
                frame_area,
                &scene,
                state,
                installed,
                &description,
                show_help,
                notice.as_deref(),
            );
        })?;

        let tick_rate = Duration::from_millis(state.update_interval_ms.max(100));
        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_default();
        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    let key_str = crate::tui::input::key_event_to_str(&key);
                    keys::handle_key(
                        &key_str,
                        &mut show_help,
                        state,
                        &description,
                        &mut layer_state,
                        &mut session,
                        installed,
                        &mut notice,
                    );
                }
            }
        }
        if last_tick.elapsed() >= tick_rate {
            state.on_tick();
            tick = tick.wrapping_add(1);
            let size = (frame_area.width, frame_area.height);
            let config = layers::load_config(installed);
            if let Some(snapshot) = state.snapshot_cache() {
                let input = RenderInput {
                    snapshot,
                    state: layer_state.clone(),
                    size,
                    config,
                    tick,
                    theme: &state.current_theme,
                };
                match session.render(input) {
                    Ok((next, update)) => {
                        scene = next;
                        if let Some(update) = update {
                            layer_state = update.retain_declared(&description.state);
                        }
                        notice = None;
                    }
                    Err(error) => notice = Some(error),
                }
            }
            last_tick = Instant::now();
        }
        if state.should_quit {
            break;
        }
    }
    session.shutdown();
    Ok(())
}
