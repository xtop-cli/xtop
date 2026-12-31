use std::collections::VecDeque;

use xtop_addon_api::model::SystemSnapshot;

use super::sample::build_snapshot;

pub(crate) struct TestState {
    pub(super) snap: Option<SystemSnapshot>,
    pub(super) fg: [u8; 3],
    pub(super) bg: [u8; 3],
    pub(super) palette: [[u8; 3]; 16],
    pub(super) cpu_history: Vec<VecDeque<(f64, f64)>>,
    pub(super) mem_history: VecDeque<(f64, f64)>,
    pub(super) other_history: VecDeque<(f64, f64)>,
}

impl TestState {
    pub(crate) fn sample() -> Self {
        let mut state = Self {
            snap: Some(build_snapshot()),
            fg: [255, 255, 255],
            bg: [0, 0, 0],
            palette: [[40, 40, 40]; 16],
            cpu_history: vec![VecDeque::new(); 4],
            mem_history: VecDeque::new(),
            other_history: VecDeque::new(),
        };
        state.palette[1] = [255, 0, 0];
        state.palette[2] = [0, 255, 0];
        state.palette[3] = [255, 255, 0];
        state.palette[6] = [0, 255, 255];
        for history in &mut state.cpu_history {
            for point in 0..10 {
                history.push_back((point as f64, 20.0 + point as f64 * 5.0));
            }
        }
        for point in 0..10 {
            state
                .mem_history
                .push_back((point as f64, 40.0 + point as f64 * 2.0));
        }
        state
    }

    pub(crate) fn empty() -> Self {
        let mut state = Self::sample();
        state.snap = None;
        state
    }
}
