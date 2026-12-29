use std::path::Path;

#[cfg(unix)]
pub(crate) fn graph_path_bytes(graph: &Path) -> Option<&[u8]> {
    use std::os::unix::ffi::OsStrExt;
    Some(graph.as_os_str().as_bytes())
}

#[cfg(not(unix))]
pub(crate) fn graph_path_bytes(graph: &Path) -> Option<&[u8]> {
    graph.to_str().map(str::as_bytes)
}

#[cfg(test)]
#[path = "graph_path_bytes_tests.rs"]
mod tests;
