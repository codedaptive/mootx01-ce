use std::path::Path;

pub(super) fn backup_record_count(folder: &Path) -> usize {
    match std::fs::read_dir(folder) {
        Ok(entries) => entries
            .map(|entry| entry.expect("a backup entry reads"))
            .filter(|entry| entry.file_type().expect("the backup entry type reads").is_file())
            .count(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => 0,
        Err(error) => panic!("the backup folder {} reads: {error}", folder.display()),
    }
}
