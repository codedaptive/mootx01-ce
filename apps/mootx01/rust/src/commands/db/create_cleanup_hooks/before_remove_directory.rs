use super::*;

pub(in crate::commands::db) fn before_remove_directory(path: &Path) -> Result<(), String> {
    DIRECTORY_REMOVAL.with(|slot| match slot.borrow_mut().as_mut() {
        Some(hook) => hook(path),
        None => Ok(()),
    })
}
