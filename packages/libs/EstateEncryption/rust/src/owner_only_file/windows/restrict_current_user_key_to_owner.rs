//! Making an existing key under `HKEY_CURRENT_USER` owner-only (S-570, S-590,
//! S-591), on one opened key: open it once (`OpenRegistryKey`), then refuse
//! a link, refuse another account's key and set the list, in that order
//! (`restrict_open_key`). After the call, a process of the same user can
//! still change the key (S-547 item 8's same-user residual).
//!
//! Its Win32 calls are made through `OpenRegistryKey`, which holds the
//! `unsafe` blocks. Type-checked from a Mac (`make check-windows`), never run
//! here.

use super::super::current_user_key::restrict_open_key;
use super::open_registry_key::OpenRegistryKey;
use super::user_sid::owner_only_descriptor;
use std::io;

/// Set `HKEY_CURRENT_USER\subkey`'s owner to the user the process runs as (the
/// token user) and replace its access list with one entry, `KEY_ALL_ACCESS`
/// for that user (`KA`, S-590), protected so no entry is inherited from its
/// parent. Only the owner and the access list change; the key's values stay
/// as they were.
///
/// The descriptor is built first; then the key is opened once, by
/// `RegOpenKeyExW` with `REG_OPTION_OPEN_LINK` (the key at the final name
/// itself, never the key a registry link there names) for `READ_CONTROL`,
/// `WRITE_DAC`, `WRITE_OWNER` and `KEY_QUERY_VALUE`. Every check and the set
/// run on that one key, which is closed once (`RegCloseKey`) on every path.
/// A link above the final name is still followed by the open; the owner
/// check on the opened key is what refuses another account's key reached
/// that way.
///
/// Errors (each check runs before the set, so a refusal, or a failed
/// check, changes nothing on the key):
/// - building the descriptor fails, before any open: kind `Other`, no raw
///   OS code, "owner-only access list: <call> failed: <os>";
/// - the open fails: its status as a raw OS error; a missing key is
///   `NotFound`, raw 2 (the key is never created);
/// - reading `SymbolicLinkValue` fails with a status other than 0 or 2: that
///   status as a raw OS error;
/// - the key is a registry link: kind `Other`, "owner-only access list:
///   HKEY_CURRENT_USER\<subkey> is a registry link";
/// - reading the token user or the key's owner (`GetSecurityInfo`) fails:
///   kind `Other`, no raw OS code, "owner-only access list: <call> failed:
///   <os>";
/// - another account owns the key (or it has no owner): kind
///   `PermissionDenied`, "owner-only access list: HKEY_CURRENT_USER\<subkey>
///   belongs to another account";
/// - `RegSetKeySecurity` fails: its status as a raw OS error.
///
/// Windows only.
pub fn restrict_current_user_key_to_owner(subkey: &str) -> io::Result<()> {
    let descriptor = owner_only_descriptor("KA", "")?;
    let key = OpenRegistryKey::open_no_follow(subkey, descriptor)?;
    restrict_open_key(&key, subkey)
}
