//! Input/search/fullscreen/help/quit UI-state helpers for [`AppState`].

use super::AppState;
use crate::core::state::view::{FullScreenWidget, InputMode};
use std::time::{Duration, Instant};

impl AppState {
    pub fn toggle_fullscreen(&mut self) {
        self.full_screen_widget = match self.full_screen_widget {
            FullScreenWidget::None => FullScreenWidget::Cpu,
            _ => FullScreenWidget::None,
        };
    }

    pub fn cycle_fullscreen_widget(&mut self) {
        self.full_screen_widget = self.full_screen_widget.next();
    }

    pub fn start_search(&mut self) {
        self.input_mode = InputMode::Searching;
        self.search_query.clear();
    }

    pub fn search_push_char(&mut self, c: char) {
        self.search_query.push(c);
    }

    pub fn search_pop_char(&mut self) {
        self.search_query.pop();
    }

    pub fn end_search(&mut self) {
        self.input_mode = InputMode::Normal;
    }

    pub fn toggle_help(&mut self) {
        self.show_help = !self.show_help;
    }

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    /// Show a short feedback message for a few seconds.
    pub fn notify(&mut self, message: impl Into<String>) {
        self.notice = Some(message.into());
        self.notice_until = Some(Instant::now() + Duration::from_secs(5));
    }

    pub fn dismiss_notice(&mut self) {
        self.notice = None;
        self.notice_until = None;
    }

    /// Drop an expired notice; called from the run loop.
    pub fn expire_notice(&mut self) {
        if self
            .notice_until
            .is_some_and(|deadline| Instant::now() >= deadline)
        {
            self.dismiss_notice();
        }
    }
}
