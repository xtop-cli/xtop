use serde::{Deserialize, Serialize};

use super::Op;

/// The guest's answer to a render request: an ordered list of primitives.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DrawList {
    #[serde(default)]
    pub ops: Vec<Op>,
}

impl DrawList {
    /// Create an empty draw list.
    pub fn new() -> Self {
        Self::default()
    }

    /// Append an op and return the list for chaining.
    pub fn push(&mut self, op: Op) -> &mut Self {
        self.ops.push(op);
        self
    }
}
