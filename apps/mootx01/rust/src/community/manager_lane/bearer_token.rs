//! `bearer_token`: the token a request presents in `Authorization: Bearer`.
//! Nothing here logs it.

use super::trim_space_separators::trim_space_separators;
use std::collections::BTreeMap;

/// The `authorization` header's value after a `Bearer ` prefix in any ASCII
/// case, trimmed of tab and Unicode space separators; `None` with no such
/// header or another scheme. The token may come back empty; the gate
/// refuses an empty token as missing.
pub(super) fn bearer_token(headers: &BTreeMap<String, String>) -> Option<&str> {
    const PREFIX: &str = "bearer ";
    let value = headers.get("authorization")?;
    let scheme = value.get(..PREFIX.len())?;
    scheme.eq_ignore_ascii_case(PREFIX).then(|| trim_space_separators(&value[PREFIX.len()..]))
}

#[cfg(test)] #[path = "bearer_token_tests.rs"] mod tests;
