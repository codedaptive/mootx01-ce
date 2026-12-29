//! What a read-only open of an entry whose `OwnerOnlyTarget::open` open was
//! denied could read. Compiled on Windows and in unit tests, so
//! `denied_open_error` is unit-tested on any host; only Windows builds read
//! the facts.

/// The facts a denied open is classified on. The paths are UTF-16 with no
/// trailing NUL. The attributes, the link count and the paths are required:
/// when the read-only handle cannot read them there are no facts at all. Only
/// the volume flags and the owner may be `None`, when that read failed.
pub(crate) struct DeniedFacts<'a> {
    /// The handle's file attributes.
    pub(crate) attributes: u32,
    /// The entry's hard-link count, read with the attributes in one call.
    pub(crate) number_of_links: u32,
    /// The path the caller named, in the form `long_path_form` gives.
    pub(crate) named_path: &'a [u16],
    /// The path the handle reports (`GetFinalPathNameByHandleW`).
    pub(crate) final_path: &'a [u16],
    /// The file-system flags of the entry's volume.
    pub(crate) volume_flags: Option<u32>,
    /// Whether the entry's owner is the user this process runs as; `None`
    /// when the handle has no `READ_CONTROL` or the read failed.
    pub(crate) owner_is_current_user: Option<bool>,
}
