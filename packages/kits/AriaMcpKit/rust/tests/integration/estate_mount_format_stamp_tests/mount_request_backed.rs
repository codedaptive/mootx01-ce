use aria_mcp::estate_registry::EstateOpening;
use aria_mcp::server::RuntimeEstate;
use genius_locus_kit::EstateRecord;
use persistence_kit::{EstateEncryptionConfig, InstallKeyBackup};

pub(super) fn mount_request_backed(
    record: &EstateRecord,
    encryption_config: EstateEncryptionConfig,
    backup: InstallKeyBackup,
) -> RuntimeEstate {
    RuntimeEstate::Sqlite {
        record: record.clone(),
        opening: EstateOpening { install_key_backup: Some(backup), ..EstateOpening::TRANSIENT },
        encryption_config,
    }
}
