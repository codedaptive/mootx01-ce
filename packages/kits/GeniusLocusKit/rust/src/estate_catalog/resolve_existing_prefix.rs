use std::ffi::OsString;
use std::path::Component;
use std::path::Path;
use std::path::PathBuf;

pub(super) fn resolve_existing_prefix(path: &Path) -> Option<(PathBuf, Vec<OsString>)> {
    let components: Vec<Component<'_>> = path.components().collect();
    (1..=components.len()).rev().find_map(|split| {
        let existing = std::fs::canonicalize(components[..split].iter().collect::<PathBuf>()).ok()?;
        let tail = components[split..].iter().map(|component| component.as_os_str().to_os_string()).collect();
        Some((existing, tail))
    })
}
