//! Places a new binary at the install location.

use std::path::{Path, PathBuf};

use super::release_error::ReleaseError;
use super::upgrade_placements::upgrade_placements;

pub fn place_binary(new_binary: &Path, home: &Path) -> Result<PathBuf, ReleaseError> {
    let bin_dir = home.join(".mootx01").join("bin");
    std::fs::create_dir_all(&bin_dir)?;
    #[cfg(not(target_os = "windows"))]
    let (exe_suffix, beside_exe): (&str, &[&str]) = ("", &[]);
    #[cfg(target_os = "windows")]
    let (exe_suffix, beside_exe): (&str, &[&str]) = (".exe", &["DirectML.dll"]);
    for (source, target) in upgrade_placements(new_binary, &bin_dir, exe_suffix, beside_exe) {
        place_file(&source, &target)?;
    }
    let target = bin_dir.join(format!("mootx01{exe_suffix}"));
    #[cfg(unix)]
    refresh_links(home, &bin_dir, &target)?;
    Ok(target)
}

#[cfg(not(target_os = "windows"))]
fn place_file(source: &Path, target: &Path) -> Result<(), ReleaseError> {
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    let staging = target.with_file_name(format!(".{name}.new"));
    std::fs::copy(source, &staging)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&staging, std::fs::Permissions::from_mode(0o755))?;
    }
    std::fs::rename(&staging, target)?;
    Ok(())
}

#[cfg(target_os = "windows")]
fn place_file(source: &Path, target: &Path) -> Result<(), ReleaseError> {
    if target.exists() {
        let mut old = target.as_os_str().to_owned();
        old.push(".old");
        let old = PathBuf::from(old);
        let _ = std::fs::remove_file(&old);
        std::fs::rename(target, &old)?;
    }
    std::fs::copy(source, target)?;
    Ok(())
}

#[cfg(unix)]
fn refresh_links(home: &Path, bin_dir: &Path, target: &Path) -> Result<(), ReleaseError> {
    let botlink = bin_dir.join("mootx01-botLink");
    if std::fs::symlink_metadata(&botlink).is_ok() {
        std::fs::remove_file(&botlink)?;
    }
    std::os::unix::fs::symlink("mootx01", &botlink)?;

    let local_bin = home.join(".local/bin");
    std::fs::create_dir_all(&local_bin)?;
    let link = local_bin.join("mootx01");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(target, &link)?;
    Ok(())
}

#[cfg(test)]
#[path = "place_binary_tests.rs"]
mod tests;
