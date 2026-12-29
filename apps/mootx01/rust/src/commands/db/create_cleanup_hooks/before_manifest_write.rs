use super::*;

pub(in crate::commands::db) fn before_manifest_write(record: &EstateRecord) -> Result<(), String> {
    MANIFEST.with(|slot| match slot.borrow_mut().as_mut() {
        Some(hook) => hook(record),
        None => Ok(()),
    })
}
