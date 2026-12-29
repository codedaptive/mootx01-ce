use std::path::PathBuf;

#[cfg(target_os = "windows")]
const HOME_VARIABLE: &str = "USERPROFILE";
#[cfg(not(target_os = "windows"))]
const HOME_VARIABLE: &str = "HOME";

pub(crate) fn home_dir() -> PathBuf {
    home_from(std::env::var(HOME_VARIABLE).ok())
}

fn home_from(value: Option<String>) -> PathBuf {
    value.map_or_else(|| PathBuf::from("."), PathBuf::from)
}

#[cfg(test)]
#[path = "home_dir_tests.rs"]
mod tests;
