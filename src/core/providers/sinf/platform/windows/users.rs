//! Windows process user-id mapping.
//!
//! sinf reports Windows user ids as SID strings; the kernel's numeric uid
//! table only matches numbers, so the trailing RID is exposed.

/// The trailing numeric RID of a SID string, or the input when it is not a
/// SID tail.
fn rid_of_sid(sid: &str) -> String {
    match sid
        .rsplit('-')
        .next()
        .and_then(|tail| tail.parse::<u32>().ok())
    {
        Some(rid) => rid.to_string(),
        None => sid.to_string(),
    }
}

/// Process user id as the numeric RID used by the kernel uid table.
pub fn read_process_user_id(process: &sinf::system::Process) -> Option<String> {
    process.user_id().map(|uid| rid_of_sid(&uid.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sid_rid_is_the_trailing_subauthority() {
        assert_eq!(
            rid_of_sid("S-1-5-21-755981696-3701129900-2136851656-1000"),
            "1000"
        );
        assert_eq!(rid_of_sid("S-1-5-18"), "18");
        assert_eq!(rid_of_sid("S-1-0-0"), "0");
        assert_eq!(rid_of_sid(""), "");
    }
}
