use super::*;

pub(in crate::commands::db) fn before_remove_estate_entry(path: &Path) -> io::Result<()> {
    REMOVAL.with(|slot| match slot.borrow_mut().as_mut() {
        Some(hook) => hook(path),
        None => Ok(()),
    })
}
