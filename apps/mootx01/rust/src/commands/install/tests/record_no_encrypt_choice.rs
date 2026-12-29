// codechi:test rit
use genius_locus_kit::{EstateBackend, EstateCatalog, EstateManifestEncryption, EstateRecord, EstateRecordKind};

use super::super::*;
use crate::test_support::{InstallTreeHomeOverride, ScratchDir};

#[test]
fn record_no_encrypt_choice_refuses_inside_the_tree_records_outside_it_and_keeps_off() {
    let rows = [
        ("inside the tree", ".mootx01/work", false, false, false, false, vec![]),
        ("outside the tree", "elsewhere/work", true, false, false, false, vec![
            "Estate encryption: DISABLED (--no-encrypt). The estate will be stored unencrypted.",
            "  Run `mootx01 upgrade` at any time to encrypt it.",
        ]),
        ("pending", "elsewhere/work", true, false, false, false, vec![
            "Estate encryption: the --no-encrypt choice was not recorded: a key is held for this estate, so its encryption is pending.",
            "  Run `mootx01 upgrade` to encrypt it.",
        ]),
        ("off absent", "elsewhere/work", true, true, false, false, vec![
            "Estate encryption: OFF (recorded in estate.json); the new estate will be created UNENCRYPTED.",
        ]),
        ("off empty", "elsewhere/work", true, true, true, false, vec![
            "Estate encryption: OFF (recorded in estate.json); the new estate will be created UNENCRYPTED.",
        ]),
        ("unreadable manifest", "elsewhere/work", true, false, false, true, vec![]),
    ];
    let mut failures = Vec::new();
    for (name, relative, allowed, off, empty, unreadable, lines) in rows {
        let mut row = Vec::new();
        let _lock = crate::core::estate_adoption::CONFIGURATION_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let scratch = ScratchDir::new("mootx01-install-no-encrypt-choice");
        std::fs::create_dir_all(&*scratch).unwrap();
        let home = std::fs::canonicalize(&*scratch).unwrap().join("home");
        let _home = InstallTreeHomeOverride::set(&home);
        let directory = home.join(relative);
        if allowed {
            std::fs::create_dir_all(&directory).unwrap();
        }
        let record = EstateRecord::with("work", directory.clone(), EstateRecordKind::Registered, EstateBackend::Sqlite);
        if name == "pending" {
            std::fs::write(record.database_path(), b"SQLite format 3\0 and a body").unwrap();
            std::fs::write(directory.join(persistence_kit::INSTALL_KEY_FILE), [42u8; 32]).unwrap();
        }
        if off {
            manifest_refresh::refresh_current_manifest(&record, None, EstateManifestEncryption::Off, None, 1).unwrap();
        }
        if empty { std::fs::write(record.database_path(), b"").unwrap(); }
        if unreadable { std::fs::write(record.manifest_path(), b"not JSON").unwrap(); }
        let before = std::fs::read(record.manifest_path()).ok();
        let result = record_no_encrypt_choice(&record, 7);
        let expected: Result<Vec<String>, String> = if unreadable {
            Err(format!("mootx01: {}", EstateCatalog::read_manifest(&record).unwrap_err()))
        } else if allowed {
            Ok(lines.into_iter().map(String::from).collect())
        } else {
            Err(format!(
                "mootx01: refused: {}/.mootx01/work is inside {}/.mootx01, which uninstall removes; choose a path outside it",
                home.display(),
                home.display()
            ))
        };
        if result != expected {
            row.push(format!("expected {expected:?}, got {result:?}"));
        }
        if unreadable && !matches!(&result, Err(e) if e.starts_with("mootx01: ") && !e.contains("could not record")) {
            row.push(format!("the refusal was wrapped: {result:?}"));
        }
        let manifest = EstateCatalog::read_manifest(&record).ok().map(|m| m.encryption);
        match (allowed, off, manifest) {
            _ if name == "pending" => {
                if record.manifest_path().exists() { row.push("pending wrote a manifest".into()); }
            }
            (true, false, Some(EstateManifestEncryption::Plaintext)) => {}
            (true, true, Some(EstateManifestEncryption::Off)) => {}
            (true, false, None) if unreadable => {}
            (false, _, None) if std::fs::symlink_metadata(&directory).is_err() => {}
            (_, _, other) => row.push(format!("manifest {other:?}, directory present: {}", directory.exists())),
        }
        if (off || unreadable) && std::fs::read(record.manifest_path()).ok() != before { row.push("manifest bytes changed".into()); }
        if row.is_empty() { eprintln!("{name}: passed"); }
        else { failures.push(format!("{name}: {}", row.join(", "))); }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
