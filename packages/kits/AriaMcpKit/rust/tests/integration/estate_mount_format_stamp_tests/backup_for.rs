use genius_locus_kit::EstateRecord;
use persistence_kit::InstallKeyBackup;

use super::backup_beside::backup_beside;

pub(super) fn backup_for(record: &EstateRecord) -> InstallKeyBackup {
    backup_beside(&record.directory)
}
