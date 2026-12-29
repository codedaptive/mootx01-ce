// codechi:test zut
// Tests of clear_plaintext_declaration over a registered SQLite estate.

use crate::estate_catalog::{EstateBackend, EstateCatalog, EstateManifest, EstateManifestEncryption};
use crate::estate_format::EstateFormatVersion;
use super::EstateDeclarationClearError::Contradicted;
use super::EstateOpenPosture;
use super::EstatePostureMismatch::PlaintextDeclaredOnNonPlaintextFile;
use super::test_support::scratch;

/// Clears this thread's configuration directory on drop, pass or panic.
struct ConfigurationOverride;

impl Drop for ConfigurationOverride {
    fn drop(&mut self) {
        EstateCatalog::set_configuration_directory_override(None);
    }
}

#[test]
fn clear_plaintext_declaration_clears_only_a_stale_declaration_the_file_allows() {
    use EstateManifestEncryption::{Encrypted, Off, Plaintext};

    let below = EstateFormatVersion { major: 1, minor: 18 };
    let at = EstateFormatVersion { major: 1, minor: 19 };
    let plaintext: &[u8] = b"SQLite format 3\0 and a body";
    let ciphertext: &[u8] = &[0xA7; 4096];
    let mut failures = Vec::new();
    for (name, contents, manifest, marker, expected, kept) in [
        ("plaintext file, plaintext declared below 1.19", Some(plaintext), Some((Plaintext, below)), false, Ok(true), false),
        ("absent file, plaintext declared below 1.19", None, Some((Plaintext, below)), false, Ok(true), false),
        ("empty file, plaintext declared below 1.19", Some(&b""[..]), Some((Plaintext, below)), false, Ok(false), true),
        ("ciphertext file, plaintext declared below 1.19", Some(ciphertext), Some((Plaintext, below)), false,
         Err(Contradicted(PlaintextDeclaredOnNonPlaintextFile)), true),
        ("plaintext file, plaintext declared at 1.19", Some(plaintext), Some((Plaintext, at)), false, Ok(false), true),
        ("plaintext file, plaintext declared below 1.19, no-encrypt marker", Some(plaintext), Some((Plaintext, below)), true, Ok(false), true),
        ("plaintext file, encrypted declared below 1.19", Some(plaintext), Some((Encrypted, below)), false, Ok(false), true),
        ("plaintext file, off declared below 1.19", Some(plaintext), Some((Off, below)), false, Ok(false), true),
        ("plaintext file, no manifest", Some(plaintext), None, false, Ok(false), false),
    ] {
        if std::panic::catch_unwind(|| {
            let dir = scratch(name);
            EstateCatalog::set_configuration_directory_override(Some(dir.to_path_buf()));
            let _reset = ConfigurationOverride;
            let directory = dir.join("databases/work");
            std::fs::create_dir_all(&directory).unwrap();
            let mut catalog = EstateCatalog::create().unwrap();
            catalog.register("work", &directory, EstateBackend::Sqlite).unwrap();
            let record = catalog.record_named("work").unwrap().clone();
            if let Some(contents) = contents {
                std::fs::write(record.database_path(), contents).unwrap();
            }
            if let Some((encryption, format)) = manifest {
                let manifest = EstateManifest::new("work", 1, format, encryption, "2026-09-08T00:00:00Z");
                EstateCatalog::write_manifest(&manifest, &record).unwrap();
            }
            if marker {
                std::fs::write(directory.join("no-encrypt"), b"").unwrap();
            }

            let actual = EstateOpenPosture::clear_plaintext_declaration(&catalog, &record);

            assert_eq!(actual, expected, "{name}");
            if let Err(error) = actual {
                assert_eq!(error.to_string(), "the estate's manifest declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). The declaration is left in place: a plaintext declaration is cleared only over a plaintext or absent database file.", "{name}");
            }
            assert_eq!(directory.join("estate.json").exists(), kept, "{name}: estate.json");
            assert_eq!(std::fs::read(record.database_path()).ok().as_deref(), contents, "{name}: database bytes");
        }).is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
