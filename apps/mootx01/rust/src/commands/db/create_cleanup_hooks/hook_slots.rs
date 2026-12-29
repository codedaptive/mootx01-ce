// One table of test-seam state (ruling R-constants): the six hook slots and the six aliases naming their types.
use super::*;
use crate::core::resident_marker::ResidentMarker;
use std::cell::RefCell;

pub(super) type ManifestHook = Box<dyn FnMut(&EstateRecord) -> Result<(), String>>;
pub(super) type RemovalHook = Box<dyn FnMut(&Path) -> io::Result<()>>;
pub(super) type DirectoryRemovalHook = Box<dyn FnMut(&Path) -> Result<(), String>>;
pub(super) type KeyRemovalHook = Box<dyn FnMut(&Path)>;
pub(super) type IdentityReadHook = Box<dyn FnMut(Uuid)>;
pub(super) type LiveResidentHook = Box<dyn FnMut(&Path) -> Option<ResidentMarker>>;
thread_local! {
    pub(super) static MANIFEST: RefCell<Option<ManifestHook>> = RefCell::new(None);
    pub(super) static REMOVAL: RefCell<Option<RemovalHook>> = RefCell::new(None);
    pub(super) static DIRECTORY_REMOVAL: RefCell<Option<DirectoryRemovalHook>> = RefCell::new(None);
    pub(super) static KEY_REMOVAL: RefCell<Option<KeyRemovalHook>> = RefCell::new(None);
    pub(super) static IDENTITY_READ: RefCell<Option<IdentityReadHook>> = RefCell::new(None);
    pub(super) static LIVE_RESIDENT: RefCell<Option<LiveResidentHook>> = RefCell::new(None);
}
