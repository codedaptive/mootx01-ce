//! `VaultComponentKind`: what a vault path component is expected to be.

/// The type a vault entry is opened as, or is listed as, links not followed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VaultComponentKind {
    Folder,
    File,
}
