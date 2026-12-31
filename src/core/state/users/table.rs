use std::collections::HashMap;
use std::fs;

/// Extract the numeric uid/RID from a sinf user id string.
///
/// Unix ids are numeric; Windows ids are SID strings (`S-1-5-21-...-1000`),
/// so the trailing RID is used there (matching the process user ids exposed
/// by the platform probe).
fn numeric_uid(id: &str) -> Option<u32> {
    id.parse::<u32>()
        .ok()
        .or_else(|| id.rsplit('-').next()?.parse::<u32>().ok())
}

/// Login names keyed by numeric uid.
#[derive(Debug, Default, Clone)]
pub struct Users {
    by_uid: HashMap<u32, String>,
}

impl Users {
    /// Load the user table from sinf's platform user directory. On macOS
    /// `/etc/passwd` only carries system accounts, so the interactive users
    /// come from Directory Services; on Windows the SID tails are numeric
    /// RIDs. `/etc/passwd` is parsed only when sinf returns no users; on
    /// platforms without either source the table stays empty and the
    /// numeric-uid fallback applies everywhere.
    pub fn load() -> Self {
        let mut users = Self::default();
        if let Ok(list) = sinf::user::Users::new_with_refreshed_list() {
            for user in &list {
                if let Some(uid) = numeric_uid(&user.id().to_string()) {
                    users.by_uid.insert(uid, user.name().to_string());
                }
            }
        }
        if users.by_uid.is_empty() {
            if let Ok(contents) = fs::read_to_string("/etc/passwd") {
                users = Self::parse(&contents);
            }
        }
        users
    }

    /// Parse `passwd(5)` text into a uid → name table (pure, testable).
    pub(super) fn parse(contents: &str) -> Self {
        let mut by_uid = HashMap::new();
        for line in contents.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut fields = line.splitn(7, ':');
            let (Some(name), Some(_password), Some(uid), Some(_gid)) =
                (fields.next(), fields.next(), fields.next(), fields.next())
            else {
                continue;
            };
            if name.is_empty() {
                continue;
            }
            let Ok(uid) = uid.parse::<u32>() else {
                continue;
            };
            by_uid.insert(uid, name.to_string());
        }
        Self { by_uid }
    }

    /// The login name for a uid, or `None` when unknown (numeric fallback).
    pub fn name_for(&self, uid: u32) -> Option<&str> {
        self.by_uid.get(&uid).map(String::as_str)
    }
}
