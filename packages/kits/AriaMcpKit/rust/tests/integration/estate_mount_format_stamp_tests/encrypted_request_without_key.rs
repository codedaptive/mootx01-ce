use aria_mcp::estate_registry::EstateRegistry;
use aria_mcp::server::ServerConfig;
use genius_locus_kit::EstateManifestEncryption;
use persistence_kit::estate_migration::{detect_estate_file_state, EstateFileState};
use persistence_kit::EstateEncryptionConfig;

use crate::scratch::ScratchDir;

use super::support::*;
use super::support_opens::*;

macro_rules! encrypted_create_case {
    ($name:ident, $zero:expr, $serve:expr) => {
        #[test]
        fn $name() {
            if crate::reexec::run_in_child() {
                return;
            }
            let scratch = ScratchDir::new(stringify!($name));
            setup(&scratch);
            let record = record_in(&scratch, "estate");
            if $zero {
                std::fs::create_dir_all(&record.directory).unwrap();
                std::fs::write(record.database_path(), b"").unwrap();
            }
            assert!(!key_beside(&record.directory));
            let request = mount_request_with(&record, EstateEncryptionConfig::full_database());
            if $serve {
                let result = ServerConfig::for_estate(request);
                assert!(result.is_ok(), "serve open failed: {:?}", result.err());
            } else {
                let registry = EstateRegistry::new_inmemory_bare();
                let result = registry.open_mount(request);
                assert!(result.is_ok(), "mount open failed: {:?}", result.as_ref().err());
                close_mount(&registry, &result.unwrap());
            }
            assert!(key_beside(&record.directory));
            assert_eq!(detect_estate_file_state(&record.database_path()), EstateFileState::Ciphertext);
            if $serve {
                assert_eq!(manifest_encryption(&record), EstateManifestEncryption::Encrypted);
            } else {
                assert!(!record.manifest_path().exists());
            }
            let registry = EstateRegistry::new_inmemory_bare();
            let reopened = registry.open_mount(mount_request_with(
                &record,
                EstateEncryptionConfig::full_database_with_key(key_bytes(&record)),
            ));
            assert!(reopened.is_ok(), "keyed reopen failed: {:?}", reopened.as_ref().err());
            close_mount(&registry, &reopened.unwrap());
        }
    };
}

encrypted_create_case!(mount_creates_encrypted_absent_estate_without_key, false, false);
encrypted_create_case!(mount_creates_encrypted_empty_estate_without_key, true, false);
encrypted_create_case!(serve_creates_encrypted_absent_estate_without_key, false, true);
encrypted_create_case!(serve_creates_encrypted_empty_estate_without_key, true, true);
