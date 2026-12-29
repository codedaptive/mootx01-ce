#[cfg(unix)]
use super::store_error::store_error;
use crate::estate_types::EstateError;
use std::path::Path;

pub(super) fn sync_folder(folder: &Path) -> Result<(), EstateError> {
    #[cfg(unix)]
    {
        use std::fs::File;
        File::open(folder).and_then(|file| file.sync_all())
            .map_err(|e| store_error(folder, format!("fsync identity folder: {e}")))?;
    }
    #[cfg(not(unix))]
    let _ = folder;
    Ok(())
}
