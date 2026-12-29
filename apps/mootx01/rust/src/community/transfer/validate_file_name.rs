//! `validate_file_name`: an export file name checked against its directory.

use std::path::Path;

use super::transfer_constants::{DESTINATION_FORBIDDEN, INPUT_MALFORMED};

/// `None` when `name` names a direct child of `dir`; else the denied reason
/// (Swift `validateFileName`). An empty name, a name with `/` or `\`, and `.`
/// or `..` are `input-malformed`. The joined path's parent must then be `dir`,
/// else `destination-forbidden`: once those names are refused it always is on
/// Unix, a Windows drive-relative name such as `C:x` is caught here, and the
/// check stays as the guarantee the export relies on.
pub(super) fn validate_file_name(name: &str, dir: &Path) -> Option<String> {
    if name.is_empty() || name.contains(['/', '\\']) || name == "." || name == ".." {
        return Some(INPUT_MALFORMED.to_owned());
    }
    (dir.join(name).parent() != Some(dir)).then(|| DESTINATION_FORBIDDEN.to_owned())
}

#[cfg(test)] #[path = "validate_file_name_tests.rs"] mod tests;
