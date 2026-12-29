use std::path::Path;

/// The estate's files at one instant: the main database's bytes, the `-wal`
/// file's bytes (`None` when absent), and the directory's entries with the
/// `-shm` file left out.
#[derive(Debug, PartialEq, Eq)]
pub struct DiskState {
    pub main: Option<Vec<u8>>,
    pub wal: Option<Vec<u8>>,
    pub entries: Vec<String>,
}

/// Read the estate at `dir/db_name`, its `-wal` and the directory listing.
/// Any read error other than a missing file fails the test: an unreadable
/// estate is not a state to compare.
pub fn disk_state(dir: &Path, db_name: &str) -> DiskState {
    let read = |path: std::path::PathBuf| -> Option<Vec<u8>> {
        match std::fs::read(&path) {
            Ok(bytes) => Some(bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => panic!("read {}: {error}", path.display()),
        }
    };
    let mut entries: Vec<String> = std::fs::read_dir(dir)
        .expect("read estate directory")
        .map(|entry| entry.expect("directory entry").file_name().to_string_lossy().into_owned())
        .filter(|name| !name.ends_with("-shm"))
        .collect();
    entries.sort();
    DiskState {
        main: read(dir.join(db_name)),
        wal: read(dir.join(format!("{db_name}-wal"))),
        entries,
    }
}
