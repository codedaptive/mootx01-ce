use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreEncryptionAsideFiles {
    pub aside: PathBuf,
    pub wal: PathBuf,
    pub shm: PathBuf,
}
