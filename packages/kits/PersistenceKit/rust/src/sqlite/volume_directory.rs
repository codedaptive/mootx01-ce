use std::path::Path;

pub(crate) fn volume_directory(path: &str) -> Option<&Path> {
    if path.is_empty() || path.starts_with(":memory:") {
        return None;
    }
    let parent = Path::new(path).parent()?;
    Some(if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    })
}

#[cfg(test)]
#[path = "volume_directory_tests.rs"]
mod tests;
