use std::fs::File;

use super::{rename_no_replace, FilesystemBackend};
use crate::error::QueueError;
use crate::identifier::validate_identifier;
use crate::job::JobId;

impl FilesystemBackend {
    pub(super) fn release_claimed(&self, job_id: &JobId) -> Result<(), QueueError> {
        validate_identifier(&job_id.0)?;
        let name = self.find_claimed_file(job_id)?
            .ok_or_else(|| QueueError::JobNotFound(job_id.0.clone()))?;
        let from = self.cur_dir().join(&name);
        let to = self.new_dir().join(&name);
        match rename_no_replace(&from, &to) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(QueueError::JobNotFound(job_id.0.clone()));
            }
            Err(e) => {
                return Err(QueueError::RenameFailed {
                    from: from.display().to_string(),
                    to: to.display().to_string(),
                    msg: e.to_string(),
                });
            }
        }
        if let Ok(d) = File::open(self.new_dir()) {
            let _ = d.sync_all();
        }
        Ok(())
    }
}
