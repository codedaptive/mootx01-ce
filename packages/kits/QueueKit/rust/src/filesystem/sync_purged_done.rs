// sync_purged_done: the purge's best-effort sync of done/ (SPEC B-10).

use std::fs::File;
use std::path::Path;

#[cfg(test)]
use super::purge_sync_hook;

/// Best-effort sync of `done/` for the purge's removals. The purge calls this only
/// when at least one job file was unlinked, also when a later remove failed:
/// the job files already unlinked are gone either way. Best-effort: open and
/// sync errors are ignored. In test builds an installed `purge_sync_hook`
/// performs the sync in place of `sync_all`.
pub(super) fn sync_purged_done(done: &Path) {
    let Ok(d) = File::open(done) else { return };
    #[cfg(test)]
    if purge_sync_hook::sync(done, &d) {
        return;
    }
    let _ = d.sync_all();
}
