//! Fake host sessions and a scripted launcher for adapter tests.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use super::super::client::Session;
use super::super::contract;
use super::super::host::Launcher;

#[derive(Default)]
pub(super) struct Counters {
    pub(super) renders: usize,
    pub(super) shutdowns: usize,
    pub(super) fail: bool,
}

pub(super) struct FakeSession {
    manifest: contract::Manifest,
    draw: contract::DrawList,
    counters: Arc<Mutex<Counters>>,
}

impl FakeSession {
    pub(super) fn new(name: &str, text: &str, counters: Arc<Mutex<Counters>>) -> Self {
        Self {
            manifest: contract::Manifest {
                name: name.into(),
                version: "1.2.3".into(),
                description: "fake widget".into(),
                max_processes: 7,
                api: contract::ABI_VERSION.into(),
                ..contract::Manifest::default()
            },
            draw: contract::DrawList {
                ops: vec![contract::Op::Text {
                    rect: contract::Rect::full(20, 1),
                    spans: vec![contract::Span::new(text)],
                    align: contract::Align::Left,
                    wrap: false,
                }],
            },
            counters,
        }
    }
}

impl Session for FakeSession {
    fn manifest(&mut self) -> Result<contract::Manifest, String> {
        Ok(self.manifest.clone())
    }

    fn render(&mut self, _state: &contract::State) -> Result<contract::DrawList, String> {
        let mut counters = self
            .counters
            .lock()
            .map_err(|_| "counter lock".to_string())?;
        counters.renders += 1;
        if counters.fail {
            return Err("render failed".to_string());
        }
        Ok(self.draw.clone())
    }

    fn shutdown(&mut self) {
        if let Ok(mut counters) = self.counters.lock() {
            counters.shutdowns += 1;
        }
    }
}

pub(super) enum Launch {
    Session(Box<dyn Session>),
    Fail(String),
}

pub(super) fn scripted_launcher(actions: Vec<Launch>) -> Launcher {
    let queue = Arc::new(Mutex::new(VecDeque::from(actions)));
    Arc::new(move |_module| match queue.lock() {
        Ok(mut queue) => match queue.pop_front() {
            Some(Launch::Session(session)) => Ok(session),
            Some(Launch::Fail(error)) => Err(error),
            None => Err("no scripted session left".to_string()),
        },
        Err(_) => Err("launcher lock poisoned".to_string()),
    })
}
