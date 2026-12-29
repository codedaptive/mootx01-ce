use super::*;

pub(super) fn installed_binary(home: &std::path::Path) -> PathBuf {
    #[cfg(not(target_os = "windows"))]
    { home.join(".mootx01").join("bin").join("mootx01") }
    #[cfg(target_os = "windows")]
    { home.join(".mootx01").join("bin").join("mootx01.exe") }
}

#[cfg(test)]
#[path = "installed_binary_tests.rs"]
mod tests;
