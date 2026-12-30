use super::*;

#[test]
fn parse_reads_standard_passwd_lines() {
    let users = Users::parse(
        "root:x:0:0:root:/root:/bin/bash\n\
         daemon:x:1:1:daemon:/usr/sbin:/usr/sbin/nologin\n\
         xscriptor:x:1000:1000:X Scriptor:/home/xscriptor:/bin/zsh\n",
    );
    assert_eq!(users.name_for(0), Some("root"));
    assert_eq!(users.name_for(1), Some("daemon"));
    assert_eq!(users.name_for(1000), Some("xscriptor"));
    assert_eq!(users.name_for(2), None, "unknown uid falls back to numeric");
}

#[test]
fn parse_skips_comments_blanks_and_malformed_lines() {
    let users = Users::parse(
        "# comment line\n\
         \n\
         broken-line-without-colons\n\
         user::only-three:fields\n\
         baduid:x:notanumber:0::/tmp:/bin/false\n\
         nopasswd:x::0::/tmp:/bin/false\n\
         :x:0:0::/tmp:/bin/false\n",
    );
    assert!(users.name_for(0).is_none());
    assert!(users.name_for(3).is_none());
}

#[test]
fn last_entry_wins_on_duplicate_uid() {
    let users = Users::parse("a:x:10:0::/tmp:/bin/false\nb:x:10:0::/tmp:/bin/false\n");
    assert_eq!(users.name_for(10), Some("b"));
}

#[test]
fn empty_input_yields_empty_table() {
    let users = Users::parse("");
    assert_eq!(users.name_for(0), None);
    assert!(Users::default().name_for(1000).is_none());
}
