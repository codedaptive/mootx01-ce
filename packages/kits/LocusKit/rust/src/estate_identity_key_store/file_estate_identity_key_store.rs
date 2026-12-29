#[cfg(test)]
use std::path::Path;
use std::path::PathBuf;

/// A per-user identity folder holding `<lowercase-hyphenated-estate-uuid>.key`.
///
/// Each file is exactly the 32-byte Ed25519 seed, staged in an exclusively
/// created hidden temp and fsynced before a hard link publishes it without replacement.
/// Unix files have mode 0600 and their owner-only folder is fsynced after cleanup.
/// Windows inherits the folder's per-user ACL instead of using mode bits.
pub struct FileEstateIdentityKeyStore {
    pub(super) identity_folder: PathBuf,
    #[cfg(test)]
    pub(super) test_before_write: Option<Box<IdentityTestHook>>,
    #[cfg(test)]
    pub(super) test_after_link: Option<Box<IdentityTestHook>>,
}

#[cfg(test)]
type IdentityTestHook = dyn Fn(&Path) -> std::io::Result<()> + Send + Sync;
