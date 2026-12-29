use super::*;

pub(in crate::commands::db) fn before_remove_install_key(directory: &Path) {
    KEY_REMOVAL.with(|slot| {
        if let Some(hook) = slot.borrow_mut().as_mut() {
            hook(directory);
        }
    });
}
