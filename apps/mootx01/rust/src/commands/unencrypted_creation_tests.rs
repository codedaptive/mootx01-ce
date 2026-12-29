use std::path::Path;

use super::UnencryptedCreation;

#[test]
fn notice() {
    let mut failures = Vec::new();
    for (name, kind, command, expected) in [
        ("plaintext", UnencryptedCreation::Plaintext, "preference", "mootx01 preference: created estate 'work' UNENCRYPTED at /tmp/work. Run `mootx01 upgrade` at any time to encrypt it."),
        ("off", UnencryptedCreation::Off, "facts", "mootx01 facts: created estate 'work' UNENCRYPTED at /tmp/work."),
    ] {
        let actual = kind.notice(command, "work", Path::new("/tmp/work"));
        if actual == expected { eprintln!("{name}: passed"); }
        else { failures.push(format!("{name}: expected {expected:?}, got {actual:?}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
