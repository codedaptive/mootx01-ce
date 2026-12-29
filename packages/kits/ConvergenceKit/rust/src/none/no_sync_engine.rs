use crate::SyncManifest;

pub(super) struct NoneState {
    pub(super) enabled: bool,
    pub(super) manifest: Option<SyncManifest>,
}

pub struct NoSyncEngine {
    pub(super) state: NoneState,
}

impl NoSyncEngine {
    pub fn new() -> Self {
        NoSyncEngine {
            state: NoneState {
                enabled: false,
                manifest: None,
            },
        }
    }
}

impl Default for NoSyncEngine {
    fn default() -> Self {
        Self::new()
    }
}
