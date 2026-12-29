use super::{readable_root, resolve_write_path, FILE_NAME, UNREADABLE};
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};

pub(super) fn read_config_root(
    config_dir: &Path,
) -> std::io::Result<(PathBuf, Option<serde_json::Map<String, serde_json::Value>>)> {
    let resolved = resolve_write_path(&config_dir.join(FILE_NAME))
        .map_err(|e| Error::new(e.kind(), format!("config.json could not be written: {e}")))?;
    match std::fs::read(&resolved) {
        Ok(bytes) => {
            let root = readable_root(&bytes).map_err(|reason| Error::new(ErrorKind::InvalidData, reason))?;
            Ok((resolved, Some(root)))
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok((resolved, None)),
        Err(e) => Err(Error::new(e.kind(), UNREADABLE)),
    }
}
