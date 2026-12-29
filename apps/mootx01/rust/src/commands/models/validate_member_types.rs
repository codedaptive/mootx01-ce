//! commands/models/validate_member_types.rs — refuse a tarball member that is not a regular file or directory.

use std::path::Path;
use std::process::Command;

/// Refuse a model tarball holding any member that is not a regular file or a
/// directory: a symlink or hard link member could point outside the extraction
/// directory, and a later member written through it would land there; a device
/// or FIFO is never a model file. Read from the type column of `tar -tvf` (its
/// first character: `-` a file, `d` a directory). Model install runs it after
/// `validate_tarball_members`; the binary upgrade keeps the name rule alone.
pub fn validate_member_types(tarball: &Path) -> Result<(), String> {
    let out = Command::new("tar").arg("-tvf").arg(tarball).output().map_err(|e| format!("cannot run tar -tvf: {e}"))?;
    if !out.status.success() {
        return Err(format!("tar -tvf failed for {}: {}", tarball.display(), String::from_utf8_lossy(&out.stderr).trim()));
    }
    for line in String::from_utf8_lossy(&out.stdout).lines().filter(|l| !l.is_empty()) {
        if !matches!(line.chars().next(), Some('-') | Some('d')) {
            return Err(format!("archive {}: a member is not a regular file or directory: {line:?}",
                tarball.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()));
        }
    }
    Ok(())
}
