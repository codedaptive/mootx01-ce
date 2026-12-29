use super::*;

impl Drop for Guard {
    /// Clear every thread-local hook, including when a test unwinds.
    fn drop(&mut self) {
        MANIFEST.with(|slot| *slot.borrow_mut() = None);
        REMOVAL.with(|slot| *slot.borrow_mut() = None);
        DIRECTORY_REMOVAL.with(|slot| *slot.borrow_mut() = None);
        KEY_REMOVAL.with(|slot| *slot.borrow_mut() = None);
        IDENTITY_READ.with(|slot| *slot.borrow_mut() = None);
        LIVE_RESIDENT.with(|slot| *slot.borrow_mut() = None);
    }
}
