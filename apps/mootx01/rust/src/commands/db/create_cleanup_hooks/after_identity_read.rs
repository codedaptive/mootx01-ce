use super::*;

/// Report the UUID from a completed non-federating read before disposal.
pub(in crate::commands::db) fn after_identity_read(estate_id: Uuid) {
    IDENTITY_READ.with(|slot| {
        if let Some(hook) = slot.borrow_mut().as_mut() {
            hook(estate_id);
        }
    });
}
