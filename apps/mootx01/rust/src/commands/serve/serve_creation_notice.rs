use genius_locus_kit::{EstateOpenPostureKind, EstateRecord};
use persistence_kit::estate_migration::{detect_estate_file_state, EstateFileState};

use crate::commands::unencrypted_creation::UnencryptedCreation;

pub(super) fn serve_creation_notice(record: &EstateRecord, kind: EstateOpenPostureKind) -> Option<String> {
    match kind {
        EstateOpenPostureKind::NewPlaintextDeclared => Some(format!(
            "mootx01 serve: creating estate UNENCRYPTED — its manifest {} declares plaintext. Run `mootx01 upgrade` to encrypt.",
            record.manifest_path().display()
        )),
        EstateOpenPostureKind::Off
            if matches!(
                detect_estate_file_state(&record.database_path()),
                EstateFileState::Absent | EstateFileState::Empty
            ) =>
        {
            Some(UnencryptedCreation::Off.notice("serve", &record.name, &record.directory))
        }
        _ => None,
    }
}
