use std::time::Instant;

use crate::core::config::keybinding::Keybindings;
use crate::core::config::UiStyle;
use crate::core::layout::{LayoutDef, LayoutMode};
use crate::core::plugins::runtime::{AlertThresholds, PluginWidget, SystemDataProvider};
use crate::core::plugins::PluginManager;
use crate::core::state::history::MetricsHistory;
use crate::core::state::proc_history::ProcessCpuHistory;
use crate::core::state::users::Users;
use crate::core::state::view::{FullScreenWidget, InputMode, PaletteState, ProcessSortBy};
use crate::core::theme::Theme;
use xtop_addon_api::model::SystemInfo;

pub struct AppState {
    pub(super) provider: Box<dyn SystemDataProvider>,
    pub history: MetricsHistory,
    /// Per-process CPU samples for braille sparks (UX9.1): bounded map fed
    /// every tick from the visible process list.
    pub proc_cpu_history: ProcessCpuHistory,
    /// Uid → login-name table for the processes view (UX9.1), from
    /// `/etc/passwd` on unix (empty elsewhere → numeric fallback).
    pub(crate) users: Users,
    pub should_quit: bool,
    pub layout_mode: LayoutMode,
    pub layout_index: usize,
    pub layout_defs: Vec<LayoutDef>,
    pub current_theme: Theme,
    pub themes: Vec<Theme>,
    pub selected_theme_index: usize,
    pub tick_count: f64,
    pub show_help: bool,
    pub input_mode: InputMode,
    pub search_query: String,
    pub full_screen_widget: FullScreenWidget,
    pub alerts: AlertThresholds,
    pub update_interval_ms: u64,
    /// Widget glyph style (chart charset, borders); from the user config.
    pub style: UiStyle,
    pub palette: PaletteState,
    /// Active frame effect id; applied live by the TUI effect host.
    pub effect: Option<String>,
    /// Installed widget being previewed fullscreen, if any.
    pub preview_widget: Option<String>,
    /// Short feedback message shown after a CLI-style TUI action.
    pub notice: Option<String>,
    pub(crate) notice_until: Option<Instant>,
    /// Line typed in [`InputMode::AddonAction`].
    pub addon_input: String,
    /// Addon targeted by the custom action prompt, as (kind, id).
    pub addon_target: Option<(String, String)>,
    pub keybindings: Keybindings,
    pub process_sort: ProcessSortBy,
    /// Direction of the active process sort: `true` = descending (largest
    /// first). Boots descending to keep the classic CPU%/Mem order; the sort
    /// key toggles it per column before advancing (see [`AppState::cycle_sort`]).
    pub process_sort_desc: bool,
    /// Selected process anchored by PID (not row index), so sorting/filtering
    /// or a fresh sample never makes a kill target the wrong process.
    pub process_selected_pid: Option<u32>,
    pub sys_info: SystemInfo,
    /// Latest full system sample, computed once per tick and shared by every
    /// widget/action in that frame (avoids N samples per frame).
    pub(super) last_snapshot: Option<xtop_addon_api::model::SystemSnapshot>,
    pub plugin_manager: Option<PluginManager>,
    pub plugin_widgets: Vec<PluginWidget>,
    /// Plugin ids disabled by the user; persisted in `config.json`.
    pub disabled_plugins: Vec<String>,
    /// Layout `options` of the widget currently being rendered (DR-UX1).
    ///
    /// The render engine sets this right before each pack-widget render call
    /// (from the layout node that named the widget) and resets it to `None`
    /// right after; the `crate::core::pack::WidgetState::widget_options`
    /// implementation reads it. It is `None` outside a render call and for
    /// widget instances whose layout node carries no `options` object, so
    /// behavior is byte-identical to the pre-DR-UX1 rendering. Plugin widget
    /// renderers see `HostState` (not `WidgetState`) and never observe this
    /// field; it is kernel-internal plumbing and never persists across
    /// frames.
    pub(crate) active_widget_options: Option<serde_json::Value>,
}
