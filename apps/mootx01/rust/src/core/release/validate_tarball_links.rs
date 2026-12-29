use std::path::Path;
use std::process::Command;

use super::release_error::ReleaseError;
use super::unsafe_link_member_reason::unsafe_link_member_reason;

pub(crate) fn validate_tarball_links(tarball: &Path) -> Result<(), ReleaseError> {
    let names = tar_listing(tarball, "-tf")?;
    let long_lines = tar_listing(tarball, "-tvf")?;
    let names: Vec<&str> = names.lines().filter(|l| !l.is_empty()).collect();
    let long_lines: Vec<&str> = long_lines.lines().filter(|l| !l.is_empty()).collect();
    match unsafe_link_member_reason(&names, &long_lines) {
        Some(reason) => Err(ReleaseError::Checksum(format!(
            "archive {}: {reason}",
            tarball.display()
        ))),
        None => Ok(()),
    }
}

fn tar_listing(tarball: &Path, flag: &str) -> Result<String, ReleaseError> {
    let out = Command::new("tar")
        .args([flag, &tarball.display().to_string()])
        .output()
        .map_err(|e| ReleaseError::Network(format!("cannot run tar {flag}: {e}")))?;
    if !out.status.success() {
        return Err(ReleaseError::Network(format!(
            "tar {flag} failed for {}: {}",
            tarball.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}
