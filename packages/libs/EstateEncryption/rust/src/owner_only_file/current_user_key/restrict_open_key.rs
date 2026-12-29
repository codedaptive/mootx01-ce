//! The restrict's ordered checks on its one opened `HKEY_CURRENT_USER` key:
//! refuse a link, refuse another account's key, then set the owner-only
//! list. Pure over `OpenKeySecurity`, so the order is tested on every host.

use super::open_key_security::OpenKeySecurity;
use std::io;

/// Make the opened `key` (`HKEY_CURRENT_USER\subkey`) owner-only, in order:
///
/// - a key that is a registry link is refused, kind `Other`, "owner-only
///   access list: HKEY_CURRENT_USER\<subkey> is a registry link";
/// - a key another account owns is refused, kind `PermissionDenied`,
///   "owner-only access list: HKEY_CURRENT_USER\<subkey> belongs to another
///   account", so ownership is never taken from that account;
/// - otherwise `set_owner_only` runs, once.
///
/// An error from any step is returned unchanged and no later step runs, so a
/// refusal or a failed read changes nothing.
pub(crate) fn restrict_open_key(key: &impl OpenKeySecurity, subkey: &str) -> io::Result<()> {
    if key.is_link()? {
        return Err(io::Error::other(format!(
            "owner-only access list: HKEY_CURRENT_USER\\{subkey} is a registry link"
        )));
    }
    if !key.owner_is_current_user()? {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("owner-only access list: HKEY_CURRENT_USER\\{subkey} belongs to another account"),
        ));
    }
    key.set_owner_only()
}
