//! What a `SymbolicLinkValue` query on an opened registry key says: the key
//! is a link, is not, or the query failed. Pure, so the decision is tested on
//! every host; the Windows key (`windows/open_registry_key`) applies it to its
//! `RegQueryValueExW` status and value type.

use std::io;

/// `ERROR_SUCCESS`: the value exists, and its type was read.
const FOUND: i32 = 0;
/// `ERROR_FILE_NOT_FOUND`: the key has no `SymbolicLinkValue`.
const NO_VALUE: i32 = 2;
/// `REG_LINK`: the value type only a registry link's target value has.
const REG_LINK: u32 = 6;

/// `Ok(true)` when the value exists as a `REG_LINK`; `Ok(false)` when it
/// exists with any other type or does not exist; any other status as its raw
/// OS error.
pub(crate) fn registry_link_outcome(status: i32, value_type: u32) -> io::Result<bool> {
    match status {
        FOUND => Ok(value_type == REG_LINK),
        NO_VALUE => Ok(false),
        other => Err(io::Error::from_raw_os_error(other)),
    }
}
