use std::path::Path;

use crate::core::same_windows_path::same_windows_path;

pub(crate) fn legacy_install_notice(legacy_dir: &Path, bin_dir: &Path, still_running: &[&str]) -> Option<String> {
    let programs = legacy_dir.parent()?;
    if same_windows_path(&legacy_dir.to_string_lossy(), &bin_dir.to_string_lossy()) || !legacy_dir.join("mootx01.exe").is_file() {
        return None;
    }
    let (share, lib, bin) = (programs.join("share"), programs.join("lib"), bin_dir.display());
    Some(match still_running {
        [] => format!(
            "An earlier install remains in {}, {} and {}; mootx01 now runs from {bin}, and those folders can be removed.",
            legacy_dir.display(), share.display(), lib.display(),
        ),
        [task] => format!(
            "An earlier install remains in {} and {}; mootx01 now runs from {bin}, and those folders can be removed; keep {}: task {task} still runs from it.",
            share.display(), lib.display(), legacy_dir.display(),
        ),
        tasks => format!(
            "An earlier install remains in {} and {}; mootx01 now runs from {bin}, and those folders can be removed; keep {}: tasks {} still run from it.",
            share.display(), lib.display(), legacy_dir.display(), tasks.join(" and "),
        ),
    })
}

#[cfg(test)]
#[path = "legacy_install_notice_tests.rs"]
mod tests;
