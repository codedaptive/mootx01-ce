// door_path: the file a recall's door writes its log rows to.

use super::DEFAULT_DOOR;

/// The file a recall writes its log rows to: the configured
/// path when the request names no door or the default door (`memory_search`),
/// else the sibling `<door>-<basename>` in the same directory, so a harness
/// that asks one question through two doors reads each door's rows from its
/// own file and the replay never has to tell them apart by row.
pub(crate) fn door_path(path: &str, door: Option<&str>) -> String {
    match door {
        Some(d) if !d.is_empty() && d != DEFAULT_DOOR => {
            let p = std::path::Path::new(path);
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or(path);
            match p.parent() {
                Some(dir) if !dir.as_os_str().is_empty() => dir.join(format!("{d}-{name}")).to_string_lossy().into_owned(),
                _ => format!("{d}-{name}"),
            }
        }
        _ => path.to_string(),
    }
}
