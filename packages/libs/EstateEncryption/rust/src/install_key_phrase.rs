//! The pinned detail phrases. Every detail a load gives for the state of the key
//! file or of the backup record is one of these, and so are the key-file
//! create's refusal where the key directory cannot hold a hard link
//! (`key_links_unsupported`) and the backup record write's refusal where its
//! folder can hold neither a hard link nor a no-replace rename
//! (`backup_links_unsupported`). The wording is fixed by SPEC ER-2 and § 8.7; ER-2
//! lists which phrases a test asserts.

use super::INSTALL_KEY_BYTE_COUNT;
use std::fmt::Display;

pub(crate) const KEY_FILE_ABSENT: &str = "the key file is absent";
pub(crate) fn key_file_length(count: usize) -> String {
    format!("the key file is {count} bytes, expected {INSTALL_KEY_BYTE_COUNT}")
}
/// `os` is the OS's own error text (for an `io::Error`, its Display, which on
/// Darwin reads "<strerror> (os error <errno>)").
pub(crate) fn key_file_unreadable(os: impl Display) -> String {
    format!("the key file cannot be read: {os}")
}
/// The key-file create's refusal when the publish link fails because the key
/// directory cannot hold one. `os` is the OS's own error text (for an
/// `io::Error`, its Display, "<strerror> (os error <errno>)").
pub(crate) fn key_links_unsupported(os: impl Display) -> String {
    format!("the key directory cannot hold a hard link, which the atomic key write needs: {os}")
}
/// The backup record write's refusal when the folder can hold neither a
/// hard link nor a no-replace rename (`BackupFileError::NoAtomicPublish`).
/// Unix only, like `NoAtomicPublish`.
/// `os` is the rename's OS error text (for an `io::Error`, its Display,
/// "<strerror> (os error <errno>)"). Swift's
/// `InstallKeyPhrase.backupLinksUnsupported` renders the same text.
#[cfg(unix)]
pub fn backup_links_unsupported(os: impl Display) -> String {
    format!(
        "the key backup folder can hold neither a hard link nor a no-replace rename, \
         which the atomic backup write needs: {os}"
    )
}
pub(crate) const RECORD_ABSENT: &str = "the backup record is absent";
/// `os` is the OS's own error text (for an `io::Error`, its Display, which on
/// Darwin reads "<strerror> (os error <errno>)").
pub(crate) fn record_uninspectable(os: impl Display) -> String {
    format!("the backup record cannot be inspected: {os}")
}
pub(crate) const RECORD_NOT_REGULAR: &str = "the backup record is not a regular file";
/// `os` is the OS's own error text (for an `io::Error`, its Display, which on
/// Darwin reads "<strerror> (os error <errno>)").
pub(crate) fn record_unreadable(os: impl Display) -> String {
    format!("the backup record cannot be read: {os}")
}
pub(crate) fn record_short(count: usize) -> String {
    format!("the backup record is {count} bytes, shorter than a key")
}
pub(crate) const RECORD_FOREIGN: &str = "the backup record belongs to another directory";
/// A removal found something other than a regular file at a name that has the
/// shape of a staging temp (SPEC § 8.6a). The library only ever writes a
/// regular file there, so the entry is not its own and is left alone.
pub(crate) const STAGING_TEMP_NOT_REGULAR: &str =
    "the key backup staging temp is not a regular file";
/// `os` is the OS's own error text (for an `io::Error`, its Display, which on
/// Darwin reads "<strerror> (os error <errno>)").
pub(crate) fn staging_temp_uninspectable(os: impl Display) -> String {
    format!("inspect the key backup staging temp: {os}")
}
