// codechi:test rit
use genius_locus_kit::{EstateOpenPostureKind, EstateRecord};
use crate::commands::serve::serve_creation_notice::serve_creation_notice;
use crate::test_support::ScratchDir;

#[test]
fn creation_notice() {
    use EstateOpenPostureKind::*;
    let scratch = ScratchDir::new("serve-creation-notice");
    let mut failures = Vec::new();
    for (name, kind, contents, notice) in [
        ("plaintext-declared", NewPlaintextDeclared, None, "plaintext"),
        ("off-absent", Off, None, "off"),
        ("off-empty", Off, Some(b"" as &[u8]), "off"),
        ("off-plaintext", Off, Some(b"SQLite format 3\0" as &[u8]), "none"),
        ("off-ciphertext", Off, Some(b"ciphertext fixture" as &[u8]), "none"),
        ("new-encrypted", NewEncrypted, None, "none"),
        ("existing-encrypted", ExistingEncrypted, None, "none"),
        ("existing-plaintext", ExistingPlaintext, None, "none"),
    ] {
        let record = EstateRecord::new("work", scratch.join(name));
        std::fs::create_dir_all(&record.directory).unwrap();
        if let Some(bytes) = contents { std::fs::write(record.database_path(), bytes).unwrap(); }
        let expected = match notice {
            "plaintext" => Some(format!("mootx01 serve: creating estate UNENCRYPTED — its manifest {} declares plaintext. Run `mootx01 upgrade` to encrypt.", record.manifest_path().display())),
            "off" => Some(format!("mootx01 serve: created estate 'work' UNENCRYPTED at {}.", record.directory.display())),
            _ => None,
        };
        let actual = serve_creation_notice(&record, kind);
        if actual == expected { eprintln!("{name}: passed"); }
        else { failures.push(format!("{name}: expected {expected:?}, got {actual:?}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
