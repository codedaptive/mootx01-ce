use std::fs;

use super::EstateCatalog;
use super::EstateRecord;

impl EstateCatalog {
    pub fn manifest_is_empty(record: &EstateRecord) -> bool {
        fs::symlink_metadata(record.manifest_path())
            .is_ok_and(|metadata| metadata.file_type().is_file() && metadata.len() == 0)
    }
}
