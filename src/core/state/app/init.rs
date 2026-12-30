use crate::core::config::Config;
use crate::core::layout::{layout_index_from_mode, LayoutDef};
use crate::core::plugins::runtime::SystemDataProvider;
use crate::core::state::history::MetricsHistory;
use crate::core::state::proc_history::ProcessCpuHistory;
use crate::core::state::users::Users;
use crate::core::state::view::{
    FullScreenWidget, InputMode, PalettePage, PaletteState, ProcessSortBy,
};
use crate::core::theme::Theme;
use xtop_addon_api::model::SystemInfo;

use super::state::AppState;

impl AppState {
    pub fn new(
        provider: Box<dyn SystemDataProvider>,
        themes: Vec<Theme>,
        config: Config,
        layout_defs: Vec<LayoutDef>,
    ) -> Self {
        let selected_theme_index = themes
            .iter()
            .position(|t| t.name == config.theme)
            .unwrap_or(0);
        let current_theme = themes[selected_theme_index].clone();
        let layout_index = if !config.layout_name.is_empty() {
            layout_defs
                .iter()
                .position(|l| l.name == config.layout_name)
                .unwrap_or_else(|| layout_index_from_mode(config.layout_mode, &layout_defs))
        } else {
            layout_index_from_mode(config.layout_mode, &layout_defs)
        };
        Self {
            provider,
            history: MetricsHistory::new(config.history_points),
            proc_cpu_history: ProcessCpuHistory::new(),
            users: Users::load(),
            should_quit: false,
            layout_mode: config.layout_mode,
            layout_index,
            layout_defs,
            current_theme,
            themes,
            selected_theme_index,
            tick_count: 0.0,
            show_help: false,
            input_mode: InputMode::Normal,
            search_query: String::new(),
            full_screen_widget: FullScreenWidget::None,
            alerts: config.alerts,
            update_interval_ms: config.update_interval_ms,
            style: config.style,
            palette: PaletteState {
                open: false,
                query: String::new(),
                selected: 0,
                entries: Vec::new(),
                filtered: Vec::new(),
                page: PalettePage::Main,
                addon: None,
                pressed: None,
            },
            effect: config.effect.clone(),
            preview_widget: None,
            notice: None,
            notice_until: None,
            addon_input: String::new(),
            addon_target: None,
            keybindings: config.keybindings,
            process_sort: ProcessSortBy::Cpu,
            process_sort_desc: true,
            process_selected_pid: None,
            sys_info: SystemInfo::default(),
            last_snapshot: None,
            plugin_manager: None,
            plugin_widgets: Vec::new(),
            disabled_plugins: config.disabled_plugins,
            active_widget_options: None,
        }
    }
}
