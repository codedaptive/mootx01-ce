//! commands/owner_only_pass_error.rs — why the upgrade's owner-only pass
//! stopped (S-568).

use std::path::PathBuf;

use super::upgrade_owner_only_private_files::OwnerOnlyFileFailure;

/// Why the pass stopped: a target it could not read, check or restrict, a
/// target another account owns, a file reached through a link, a junction, a
/// placeholder or a redirected path, or a file on a volume that keeps no
/// access lists (FAT, exFAT).
#[derive(Debug)]
#[cfg_attr(all(not(windows), not(test)), expect(dead_code, reason = "only the Windows pass builds and reads the error"))]
pub(crate) enum OwnerOnlyPassError {
    File(OwnerOnlyFileFailure),
    NotOwnedByRunner { path: PathBuf },
    Redirected { path: PathBuf },
    VolumeKeepsNoAccessLists { path: PathBuf },
}
