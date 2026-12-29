//! What an `lstat` of the key path found.

/// What an `lstat` of the key path found. The key path is classified without
/// following links (K-2, K-3): a link to a valid key file is still a link.
pub(crate) enum KeyPathEntry {
    Absent,
    Regular,
    /// A link, directory or other non-regular entry; the string is the
    /// `InstallKeyPathOccupied` `kind`.
    Occupied(&'static str),
}
