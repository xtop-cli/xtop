use crate::core::state::AppState;

impl AppState {
    pub(super) fn action_kill_process(&mut self) {
        if let Some(pid) = self.process_selected_pid {
            self.kill_process_by_pid(pid);
            self.process_selected_pid = None;
        }
    }
}
