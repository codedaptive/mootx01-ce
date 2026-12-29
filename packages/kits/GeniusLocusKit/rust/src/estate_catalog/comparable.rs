use std::ffi::OsString;
use std::path::Path;

use super::fold::fold;

pub(super) fn comparable(path: &Path) -> Vec<OsString> {
    path.components().map(|c| fold(c.as_os_str())).collect()
}
