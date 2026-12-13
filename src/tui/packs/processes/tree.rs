//! Optional parent/child process tree.

use crate::core::plugin_contract::model::ProcessInfo;

/// One row in the optional process tree.
pub(crate) struct TreeEntry {
    /// Index into the sorted process list.
    pub index: usize,
    /// Connector + ancestor lines, empty for depth-zero rows.
    pub prefix: String,
}

/// Build the row order and tree prefixes. The sorted/filtered list is the
/// source of truth; children are attached to their parent when the parent is
/// present, otherwise the row is a root. The traversal is iterative and
/// cycle-safe.
pub(crate) fn tree_entries(items: &[&ProcessInfo], tree: bool) -> Vec<TreeEntry> {
    if !tree {
        return items
            .iter()
            .enumerate()
            .map(|(index, _)| TreeEntry {
                index,
                prefix: String::new(),
            })
            .collect();
    }

    use std::collections::{HashMap, HashSet};
    let by_pid: HashMap<u32, usize> = items
        .iter()
        .enumerate()
        .map(|(index, process)| (process.pid, index))
        .collect();
    let mut children: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut roots = Vec::new();
    for (index, process) in items.iter().enumerate() {
        match process
            .parent_pid
            .and_then(|parent| by_pid.get(&parent).copied())
            .filter(|parent| *parent != index)
        {
            Some(parent) => children.entry(parent).or_default().push(index),
            None => roots.push(index),
        }
    }

    let mut out = Vec::with_capacity(items.len());
    let mut visited = HashSet::new();
    let mut stack: Vec<(usize, String, bool, bool)> = roots
        .iter()
        .rev()
        .map(|index| (*index, String::new(), true, true))
        .collect();
    while let Some((index, ancestor, is_last, is_root)) = stack.pop() {
        if !visited.insert(index) {
            continue;
        }
        let prefix = if is_root {
            String::new()
        } else {
            let connector = if is_last { "└─ " } else { "├─ " };
            format!("{ancestor}{connector}")
        };
        out.push(TreeEntry {
            index,
            prefix: prefix.clone(),
        });
        let child_ancestor = if is_root {
            String::new()
        } else {
            let continuation = if is_last { "   " } else { "│  " };
            format!("{ancestor}{continuation}")
        };
        if let Some(kids) = children.get(&index) {
            for (position, child) in kids.iter().enumerate().rev() {
                stack.push((
                    *child,
                    child_ancestor.clone(),
                    position + 1 == kids.len(),
                    false,
                ));
            }
        }
    }
    // Defensive fallback for malformed cyclic input: keep every row visible.
    for index in 0..items.len() {
        if visited.insert(index) {
            out.push(TreeEntry {
                index,
                prefix: String::new(),
            });
        }
    }
    out
}
