pub(crate) fn same_windows_path(a: &str, b: &str) -> bool {
    folded(a) == folded(b)
}

fn folded(path: &str) -> String {
    path.trim().trim_matches('"').replace('\\', "/").trim_end_matches('/').to_ascii_lowercase()
}

#[cfg(test)]
#[path = "same_windows_path_tests.rs"]
mod tests;
