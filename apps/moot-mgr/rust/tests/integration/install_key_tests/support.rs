// Setup shared by the install-key tests: the start instant, scratch directories, the
// memberwise config and its backup folder (support/host_config.rs), the backup-record
// checks (support/backup_records.rs), and the real binary's process wrapper with its
// control token (support/serve_child.rs), and the guard that removes a
// real-binary test's scratch HOME (support/scratch_guard.rs); those two are Unix only, like
// the tests that use them.
// The setup is one module split across support/ because in one file it would pass the
// 150-line limit (small-files rule 3); the tests import it only through this file.

mod backup_records;
mod host_config;
#[cfg(unix)]
mod scratch_guard;
#[cfg(unix)]
mod serve_child;

pub(crate) use backup_records::{assert_backup_holds, only_record, record_files};
pub(crate) use host_config::{backup_folder, cfg, make_admin_ephemeral, scratch, NOW};
#[cfg(unix)]
pub(crate) use scratch_guard::ScratchGuard;
#[cfg(unix)]
pub(crate) use serve_child::ServeChild;
