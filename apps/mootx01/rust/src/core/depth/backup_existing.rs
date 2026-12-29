use std::path::Path;

use crate::core::backup_beside::backup_beside;
use crate::core::unix_now_secs::unix_now_secs;

pub fn backup_existing(path: &Path) -> std::io::Result<()> {
    backup_beside(path, "bak", unix_now_secs()).map(drop)
}
