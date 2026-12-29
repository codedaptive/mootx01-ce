use std::path::PathBuf;

use genius_locus_kit::EstateRecord;

pub(crate) fn replaceable_estate_files(record: &EstateRecord) -> Vec<PathBuf> {
    let mut files = record.owned_file_paths();
    files.push(record.legacy_encryption_opt_out_path());
    files.push(record.directory.join(persistence_kit::INSTALL_KEY_FILE));
    if let Some(aside) = estate_encryption::pre_encryption_aside_files(&record.database_path()) {
        files.extend([aside.aside, aside.wal, aside.shm]);
    }
    files
}

#[cfg(test)]
#[path = "replaceable_estate_files_tests.rs"]
mod tests;
