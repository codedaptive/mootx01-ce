// remove_done_jobs: the purge's unlink of each done job file and its signal (SPEC B-10).

use std::fs;
use std::path::Path;

use crate::error::QueueError;
use crate::job::Job;

#[cfg(test)]
use super::purge_unlink_hook;

/// Unlink each job file in `done/`, then its signal, counting a job in
/// `removed` once its job file is unlinked. A job file already gone, such as
/// one removed by a concurrent purger, is not counted; a signal already gone is
/// ignored. Stops at the first other error, leaving `removed` at the count so
/// far.
pub(super) fn remove_done_jobs(
    done: &Path,
    jobs: impl Iterator<Item = (Job, String)>,
    removed: &mut usize,
) -> Result<(), QueueError> {
    for (job, name) in jobs {
        let path = done.join(&name);
        #[cfg(test)]
        purge_unlink_hook::before_unlink(&path);
        match fs::remove_file(&path) {
            Ok(()) => *removed += 1,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(QueueError::from(e)),
        }
        let signal = done.join(format!("{}.signal", job.id.0));
        #[cfg(test)]
        purge_unlink_hook::before_unlink(&signal);
        match fs::remove_file(&signal) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(QueueError::from(e)),
        }
    }
    Ok(())
}
