//! Command palette state logic (open/navigate/filter/execute pages).
//!
//! Lives in its own module to keep `AppState` focused; these functions only
//! touch public state fields, so they are plain `impl` additions.

use crate::core::addons::contract::AddonKind;
use crate::core::addons::{self, metadata, paths};
use crate::core::config::keybinding::Action;
use crate::core::state::save_config;
use crate::core::state::view::{InputMode, PaletteEntry, PalettePage};
use crate::core::state::AppState;
use ratatui::layout::Rect;

/// Centered frame used by the command bar. Kept separate so the renderer and
/// the regression test agree on the cleared region.
pub(crate) fn popup_area(area: Rect) -> Rect {
    let width = (area.width as f64 * 0.6).min(60.0) as u16;
    let height = (area.height as f64 * 0.6).min(30.0) as u16;
    Rect {
        x: area.x + area.width.saturating_sub(width) / 2,
        y: area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    }
}

/// Area occupied by the filtered list; mouse hit-testing uses this.
pub(crate) fn list_area(area: Rect) -> Rect {
    let popup = popup_area(area);
    Rect {
        x: popup.x + 1,
        y: popup.y + 4,
        width: popup.width.saturating_sub(2),
        height: popup.height.saturating_sub(5),
    }
}

/// Map a terminal row inside [`list_area`] to a filtered palette index.
pub(crate) fn row_index(state: &AppState, area: Rect, row: u16) -> Option<usize> {
    let list = list_area(area);
    let row = row.checked_sub(list.y)? as usize;
    if row >= list.height as usize {
        return None;
    }
    let viewport = list.height as usize;
    let offset = state
        .palette
        .selected
        .saturating_sub(viewport.saturating_sub(1));
    (offset + row < state.palette.filtered.len()).then_some(offset + row)
}

impl AppState {
    pub(crate) fn rebuild_palette(&mut self) {
        self.palette.entries.clear();
        match self.palette.page {
            PalettePage::Main => {
                self.palette.entries.push(PaletteEntry {
                    label: "Addons →".into(),
                    action: Action::NavigateAddons,
                });
                self.palette.entries.push(PaletteEntry {
                    label: "Effects →".into(),
                    action: Action::NavigateEffects,
                });
                self.palette.entries.push(PaletteEntry {
                    label: "Widgets (preview) →".into(),
                    action: Action::NavigateWidgets,
                });
                self.palette.entries.push(PaletteEntry {
                    label: "Themes →".into(),
                    action: Action::NavigateThemes,
                });
                self.palette.entries.push(PaletteEntry {
                    label: "Layouts →".into(),
                    action: Action::NavigateLayouts,
                });
                self.palette.entries.push(PaletteEntry {
                    label: "Toggle Fullscreen".into(),
                    action: Action::ToggleFullscreen,
                });
                self.palette.entries.push(PaletteEntry {
                    label: "Cycle Fullscreen Widget".into(),
                    action: Action::CycleFullscreen,
                });
                self.palette.entries.push(PaletteEntry {
                    label: "Plugins →".into(),
                    action: Action::NavigatePlugins,
                });
                self.palette.entries.push(PaletteEntry {
                    label: "Processes (filter) →".into(),
                    action: Action::Search,
                });
                self.palette.entries.push(PaletteEntry {
                    label: "Toggle Help".into(),
                    action: Action::ToggleHelp,
                });
                self.palette.entries.push(PaletteEntry {
                    label: format!(
                        "Sort: {} {}",
                        self.process_sort.label(),
                        if self.process_sort_desc { "▼" } else { "▲" }
                    ),
                    action: Action::SortByCpu,
                });
                self.palette.entries.push(PaletteEntry {
                    label: "Random Theme".into(),
                    action: Action::RandomTheme,
                });
                self.palette.entries.push(PaletteEntry {
                    label: "Exit".into(),
                    action: Action::Quit,
                });
            }
            PalettePage::Addons => {
                let mut found = false;
                for kind in paths::EXECUTABLE {
                    for addon in addons::list(kind) {
                        found = true;
                        let id = addon.manifest.id.clone();
                        let action = match kind {
                            AddonKind::Plugin | AddonKind::Extension => {
                                Action::OpenAddon(kind.dir_name().to_string(), id)
                            }
                            AddonKind::Effect => Action::SelectEffect(Some(id)),
                            AddonKind::Widget => Action::PreviewWidget(id),
                            _ => Action::Noop,
                        };
                        self.palette.entries.push(PaletteEntry {
                            label: format!(
                                "{} · {} ({})",
                                kind_label(kind),
                                addon.manifest.name,
                                addon.manifest.id
                            ),
                            action,
                        });
                    }
                }
                if !found {
                    self.palette.entries.push(PaletteEntry {
                        label: "(no runtime addons installed)".into(),
                        action: Action::Noop,
                    });
                }
            }
            PalettePage::AddonActions => {
                let mut ready = false;
                if let Some((kind, id)) = self.palette.addon.clone() {
                    if let Some(addon) = addons::find(&id) {
                        if addon.manifest.kind.dir_name() != kind {
                            self.palette.entries.push(PaletteEntry {
                                label: format!("({id} changed addon kind; reopen Addons)"),
                                action: Action::Noop,
                            });
                        } else {
                            ready = true;
                            let actions = metadata::actions(&addon);
                            for action in actions {
                                let suffix = if action.description.is_empty() {
                                    String::new()
                                } else {
                                    format!(" — {}", action.description)
                                };
                                self.palette.entries.push(PaletteEntry {
                                    label: format!("{}{suffix}", action.name),
                                    action: Action::RunAddonAction(
                                        kind.clone(),
                                        id.clone(),
                                        action.name,
                                    ),
                                });
                            }
                            self.palette.entries.push(PaletteEntry {
                                label: "Custom action…".into(),
                                action: Action::CustomAddonAction,
                            });
                        }
                    } else {
                        self.palette.entries.push(PaletteEntry {
                            label: format!("({id} is no longer installed)"),
                            action: Action::Noop,
                        });
                    }
                }
                if !ready && self.palette.addon.is_none() {
                    self.palette.entries.push(PaletteEntry {
                        label: "(no addon selected)".into(),
                        action: Action::Noop,
                    });
                }
            }
            PalettePage::Effects => {
                self.palette.entries.push(PaletteEntry {
                    label: "None (disable effects)".into(),
                    action: Action::SelectEffect(None),
                });
                for addon in addons::list(AddonKind::Effect) {
                    let active = self.effect.as_deref() == Some(addon.manifest.id.as_str());
                    self.palette.entries.push(PaletteEntry {
                        label: format!(
                            "{} {} ({})",
                            if active { "●" } else { "○" },
                            addon.manifest.name,
                            addon.manifest.id
                        ),
                        action: Action::SelectEffect(Some(addon.manifest.id.clone())),
                    });
                }
            }
            PalettePage::Widgets => {
                let widgets = addons::list(AddonKind::Widget);
                if widgets.is_empty() {
                    self.palette.entries.push(PaletteEntry {
                        label: "(no widget addons installed)".into(),
                        action: Action::Noop,
                    });
                } else {
                    for addon in widgets {
                        let id = addon.manifest.id.clone();
                        self.palette.entries.push(PaletteEntry {
                            label: format!("Preview {} ({id})", addon.manifest.name),
                            action: Action::PreviewWidget(id),
                        });
                    }
                }
            }
            PalettePage::Themes => {
                for (i, theme) in self.themes.iter().enumerate() {
                    self.palette.entries.push(PaletteEntry {
                        label: theme.name.clone(),
                        action: Action::SelectTheme(i),
                    });
                }
            }
            PalettePage::Layouts => {
                for (i, layout) in self.layout_defs.iter().enumerate() {
                    self.palette.entries.push(PaletteEntry {
                        label: layout.name.clone(),
                        action: Action::SelectLayout(i),
                    });
                }
            }
            PalettePage::Plugins => {
                let plugins = self.plugin_infos();
                if plugins.is_empty() {
                    self.palette.entries.push(PaletteEntry {
                        label: "(no plugins registered)".into(),
                        action: Action::Noop,
                    });
                } else {
                    for plugin in plugins {
                        self.palette.entries.push(PaletteEntry {
                            label: format!(
                                "{} {} ({})",
                                if plugin.enabled { "Disable" } else { "Enable" },
                                plugin.name,
                                plugin.id
                            ),
                            action: Action::TogglePlugin(plugin.id),
                        });
                    }
                }
            }
        }
        self.palette_filter();
    }

    pub(crate) fn open_palette(&mut self) {
        self.palette.open = true;
        self.palette.query.clear();
        self.palette.selected = 0;
        self.palette.page = PalettePage::Main;
        self.palette.addon = None;
        self.palette.pressed = None;
        self.rebuild_palette();
    }

    pub(crate) fn palette_navigate_to(&mut self, page: PalettePage) {
        self.palette.page = page;
        self.palette.query.clear();
        self.palette.selected = 0;
        self.palette.pressed = None;
        self.rebuild_palette();
    }

    pub(crate) fn palette_filter(&mut self) {
        let q = self.palette.query.to_lowercase();
        self.palette.filtered = self
            .palette
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| q.is_empty() || e.label.to_lowercase().contains(&q))
            .map(|(i, _)| i)
            .collect();
        if !self.palette.filtered.is_empty() {
            self.palette.selected = self.palette.selected.min(self.palette.filtered.len() - 1);
        } else {
            self.palette.selected = 0;
        }
    }

    pub(crate) fn palette_select_next(&mut self) {
        if !self.palette.filtered.is_empty() {
            self.palette.selected = (self.palette.selected + 1) % self.palette.filtered.len();
        }
    }

    pub(crate) fn palette_select_prev(&mut self) {
        if !self.palette.filtered.is_empty() {
            self.palette.selected = if self.palette.selected == 0 {
                self.palette.filtered.len() - 1
            } else {
                self.palette.selected - 1
            };
        }
    }

    /// Select a filtered row by index (mouse and tests).
    pub(crate) fn palette_select_filtered(&mut self, index: usize) {
        if index < self.palette.filtered.len() {
            self.palette.selected = index;
        }
    }

    pub(crate) fn palette_selected_action(&self) -> Option<Action> {
        self.palette
            .filtered
            .get(self.palette.selected)
            .and_then(|&i| self.palette.entries.get(i))
            .map(|e| e.action.clone())
    }

    /// Activate the selected entry, persisting config-changing actions.
    pub(crate) fn activate_palette_selection(&mut self) {
        if let Some(action) = self.palette_selected_action() {
            self.execute_action(&action);
            if action.persists() {
                save_config(self);
            }
        }
    }

    pub(crate) fn close_palette(&mut self) {
        self.palette.open = false;
        self.palette.page = PalettePage::Main;
        self.palette.addon = None;
        self.palette.pressed = None;
        self.input_mode = InputMode::Normal;
    }
}

fn kind_label(kind: AddonKind) -> &'static str {
    match kind {
        AddonKind::Plugin => "Plugin",
        AddonKind::Effect => "Effect",
        AddonKind::Widget => "Widget",
        AddonKind::Extension => "Extension",
        AddonKind::Layout => "Layout",
        AddonKind::Theme => "Theme",
    }
}
