use genius_locus_kit::{EstateCatalog, EstateManifest, EstateManifestEncryption, EstateOpenPosture,
    EstateOpenPostureError, EstateOpenPostureKeyOrigin, EstateRecord};
use genius_locus_kit::estate_format::EstateFormatVersion;
use persistence_kit::{InstallKeyBackup, INSTALL_KEY_FILE};

use crate::scratch::ScratchDir;

#[test]
fn provide_new_estate_key_respects_the_on_disk_declaration() {
    let mut failed = Vec::new();
    for (case, registered, declaration) in [
        ("encrypted manifest refuses", true, Some(EstateManifestEncryption::Encrypted)),
        ("transient encrypted refuses", false, Some(EstateManifestEncryption::Encrypted)),
        ("plaintext manifest refuses", true, Some(EstateManifestEncryption::Plaintext)),
        ("no manifest mints", true, None),
    ] {
        if std::panic::catch_unwind(|| {
            let dir = ScratchDir::new(case);
            let record = EstateRecord::new("estate", &dir);
            let database = dir.join("estate.sqlite");
            let backup = InstallKeyBackup::Directory(dir.join("key-backup"));
            let key_path = dir.join(INSTALL_KEY_FILE);
            if let Some(encryption) = declaration {
                let manifest = EstateManifest::new("estate", 44, EstateFormatVersion::CURRENT,
                    encryption, "2026-10-18T00:00:00Z");
                EstateCatalog::write_manifest(&manifest, &record).unwrap();
            }
            assert!(!key_path.exists(), "{case}");
            assert!(!dir.join("key-backup").exists(), "{case}");
            let result = EstateOpenPosture::provide_new_estate_key(&database, registered, declaration, Some(&backup));
            if !registered {
                assert!(matches!(&result, Err(EstateOpenPostureError::EncryptedEstateKeyMissing { database: db, key, detail })
                    if db == &database && key == &key_path && detail == "transient estates carry no key; only a registered estate may be encrypted"), "{case}: {result:?}");
                assert!(!key_path.exists());
                assert!(!dir.join("key-backup").exists());
                return;
            }
            match declaration {
                Some(EstateManifestEncryption::Encrypted) => {
                    assert!(matches!(result, Err(EstateOpenPostureError::EncryptedManifestWithoutKey { .. })), "{case}: {result:?}");
                    assert!(!key_path.exists(), "{case}");
                }
                Some(EstateManifestEncryption::Plaintext) => {
                    let error = result.unwrap_err();
                    assert!(matches!(&error, EstateOpenPostureError::PlaintextDeclared { database: path } if path == &database), "{case}: {error:?}");
                    assert_eq!(error.to_string(), format!("the estate at {} declares plaintext in its estate.json: it has no key, and none is made for it", database.display()));
                    assert!(!key_path.exists(), "{case}");
                    assert!(!dir.join("key-backup").exists(), "{case}");
                }
                Some(EstateManifestEncryption::Off) => unreachable!(),
                None => {
                    let (key, origin) = result.unwrap();
                    assert_eq!(origin, EstateOpenPostureKeyOrigin::Minted, "{case}");
                    assert_eq!(key.len(), 32, "{case}");
                    assert!(key_path.is_file(), "{case}");
                }
            }
        }).is_err() {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
