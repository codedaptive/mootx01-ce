use aria_mcp::estate_registry::EstateRegistry;
use aria_mcp::server::ServerConfig;
use genius_locus_kit::{EstateBackend, EstateManifestEncryption, EstateRecord, EstateRecordKind};
use persistence_kit::estate_migration::{detect_estate_file_state, EstateFileState};

use crate::scratch::ScratchDir;

use super::support::*;
use super::support_opens::*;

macro_rules! plaintext_create_case {
    ($name:ident, $zero:expr, $serve:expr, $seeded:expr, $transient:expr) => {
        #[test]
        fn $name() {
            if crate::reexec::run_in_child() {
                return;
            }
            let scratch = ScratchDir::new(stringify!($name));
            setup(&scratch);
            let record = if $transient {
                EstateRecord::with("estate", scratch.join("estates").join("estate"), EstateRecordKind::Transient, EstateBackend::Sqlite)
            } else {
                record_in(&scratch, "estate")
            };
            absent_estate_with_key(&record);
            if $zero {
                std::fs::write(record.database_path(), b"").unwrap();
            }
            if $seeded {
                earlier_manifest_at(&record, EstateManifestEncryption::Plaintext);
            } else {
                assert!(!record.manifest_path().exists());
            }
            let key_before = key_bytes(&record);
            let manifest_before = record.manifest_path().exists().then(|| manifest_bytes(&record));
            let request = mount_request(&record);
            if $serve {
                let result = ServerConfig::for_estate(request);
                assert!(result.is_ok(), "serve open failed: {:?}", result.err());
            } else {
                let registry = EstateRegistry::new_inmemory_bare();
                let result = registry.open_mount(request);
                assert!(result.is_ok(), "mount open failed: {:?}", result.as_ref().err());
                close_mount(&registry, &result.unwrap());
            }
            assert_eq!(detect_estate_file_state(&record.database_path()), EstateFileState::Plaintext);
            assert_eq!(key_bytes(&record), key_before);
            if $seeded {
                assert_eq!(Some(manifest_bytes(&record)), manifest_before);
                assert_eq!(manifest_encryption(&record), EstateManifestEncryption::Plaintext);
            } else if $serve {
                assert!(record.manifest_path().exists());
                assert_eq!(manifest_encryption(&record), EstateManifestEncryption::Off);
            } else {
                assert!(!record.manifest_path().exists());
            }
        }
    };
}

plaintext_create_case!(mount_creates_plaintext_absent_estate_with_key, false, false, true, false);
plaintext_create_case!(mount_creates_plaintext_empty_estate_with_key, true, false, true, false);
plaintext_create_case!(serve_creates_plaintext_absent_estate_with_key, false, true, true, false);
plaintext_create_case!(serve_creates_plaintext_empty_estate_with_key, true, true, true, false);
plaintext_create_case!(mount_creates_plaintext_absent_estate_with_key_and_no_manifest, false, false, false, false);
plaintext_create_case!(mount_creates_plaintext_empty_estate_with_key_and_no_manifest, true, false, false, false);
plaintext_create_case!(serve_creates_plaintext_absent_estate_with_key_and_no_manifest, false, true, false, false);
plaintext_create_case!(serve_creates_plaintext_empty_estate_with_key_and_no_manifest, true, true, false, false);
plaintext_create_case!(serve_creates_plaintext_absent_transient_estate_with_key, false, true, false, true);
plaintext_create_case!(serve_creates_plaintext_empty_transient_estate_with_key, true, true, false, true);
