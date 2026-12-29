//! Refuses an archive with an unsafe member.

use std::path::Path;
use std::process::Command;

use super::release_error::ReleaseError;
use super::unsafe_member_reason::unsafe_member_reason;

pub fn validate_tarball_members(tarball: &Path) -> Result<(), ReleaseError> {
    let out = Command::new("tar")
        .args(["-tf", &tarball.display().to_string()])
        .output()
        .map_err(|e| ReleaseError::Network(format!("cannot run tar -tf: {e}")))?;
    if !out.status.success() {
        return Err(ReleaseError::Network(format!(
            "tar -tf failed for {}: {}",
            tarball.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    let listing = String::from_utf8_lossy(&out.stdout);
    for member in listing.lines() {
        if let Some(reason) = unsafe_member_reason(member) {
            return Err(ReleaseError::Checksum(format!(
                "archive {}: {reason}",
                tarball.display()
            )));
        }
    }
    Ok(())
}
