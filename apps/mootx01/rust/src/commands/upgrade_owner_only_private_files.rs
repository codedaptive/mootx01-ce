//! commands/upgrade_owner_only_private_files.rs — the upgrade's owner-only pass
//! over the private files an earlier install wrote: the sensitivity hashes file,
//! each estate's install key (`db.key`), the install key backup folder with its
//! record files, and the backup's registry subkey (S-559 item 4, S-564, S-570).
//!
//! On Windows the hashes file and each `db.key` inherited their folder's access
//! list, so `upgrade` restricts each one to its owner; so is a backup folder
//! and its records when `InstallKeyBackup::platform_default` names one, and the
//! backup's `HKEY_CURRENT_USER` subkey when it names the registry (as it does on
//! Windows) and the subkey exists; the pass never creates it. The pass runs in
//! two phases: it first opens each file once and checks that the user the
//! upgrade runs as owns every target, that no file is reached through a link,
//! a junction, a placeholder or a redirected path, and that every file's
//! volume keeps access lists (not FAT or exFAT), and changes nothing on any
//! target unless all of them pass (S-568, S-587). A redirected file is
//! refused, not skipped; a missing file is skipped.
//! Elsewhere the files were created owner-only (0600 files, a 0700 backup
//! folder), and the pass is not compiled, so nothing calls the helpers that
//! build and check its targets; they stay compiled for the tests.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

#[cfg(windows)]
use persistence_kit::InstallKeyBackup;

#[cfg(windows)]
use super::upgrade::StepCause;
#[cfg(windows)]
use super::{
    backup_paths::backup_paths, key_target::KeyTarget, owner_only_pass_step_cause::owner_only_pass_step_cause,
    restrict_private_files::restrict_private_files, target_refusal::TargetRefusal,
};

mod owner_only_file_failure;
mod private_file_paths;
// The pass is compiled only on Windows (see the module doc), so its file is too.
#[cfg(windows)]
mod restrict_private_files_on_this_platform;

pub(crate) use owner_only_file_failure::OwnerOnlyFileFailure;
#[cfg_attr(all(not(windows), not(test)), expect(unused_imports, reason = "only the Windows pass reads the paths"))]
pub(crate) use private_file_paths::private_file_paths;
#[cfg(windows)]
pub(crate) use restrict_private_files_on_this_platform::restrict_private_files_on_this_platform;

#[cfg(test)]
#[path = "upgrade_owner_only_private_files_tests.rs"]
mod tests;
