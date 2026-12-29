use std::path::Path;

use crate::sibling;
use crate::{pre_encryption_aside, PreEncryptionAsideFiles};

pub fn pre_encryption_aside_files(path: &Path) -> Option<PreEncryptionAsideFiles> {
    let aside = pre_encryption_aside(path)?;
    Some(PreEncryptionAsideFiles {
        wal: sibling(&aside, "-wal"),
        shm: sibling(&aside, "-shm"),
        aside,
    })
}
