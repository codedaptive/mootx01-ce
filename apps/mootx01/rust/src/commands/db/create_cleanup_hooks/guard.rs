use super::*;

pub(in crate::commands::db) struct Guard;
impl Guard {
    pub(in crate::commands::db) fn install(manifest: ManifestHook, removal: RemovalHook) -> Self {
        MANIFEST.with(|slot| assert!(slot.borrow_mut().replace(manifest).is_none()));
        REMOVAL.with(|slot| assert!(slot.borrow_mut().replace(removal).is_none()));
        Self
    }
    pub(in crate::commands::db) fn with_directory_removal(self, removal: DirectoryRemovalHook) -> Self {
        DIRECTORY_REMOVAL.with(|slot| assert!(slot.borrow_mut().replace(removal).is_none()));
        self
    }
    pub(in crate::commands::db) fn with_key_removal(self, removal: KeyRemovalHook) -> Self {
        KEY_REMOVAL.with(|slot| assert!(slot.borrow_mut().replace(removal).is_none()));
        self
    }
    /// Observe a successful UUID read after its estate handle is closed.
    pub(in crate::commands::db) fn with_identity_read(self, read: IdentityReadHook) -> Self {
        IDENTITY_READ.with(|slot| assert!(slot.borrow_mut().replace(read).is_none()));
        self
    }
    /// Supply the resident named by the checked directory's marker.
    pub(in crate::commands::db) fn with_live_resident(self, probe: LiveResidentHook) -> Self {
        LIVE_RESIDENT.with(|slot| assert!(slot.borrow_mut().replace(probe).is_none()));
        self
    }
}
