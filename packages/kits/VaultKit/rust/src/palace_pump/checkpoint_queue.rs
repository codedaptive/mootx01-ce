use super::{PalaceItemJobPayload, PumpJobPayload};
use std::path::{Path, PathBuf};

/// A small dependency-free filesystem checkpoint queue with maildir-style
/// semantics: each job is a file under `pending/`; draining moves it to
/// `done/` only after the write completes. A crash mid-run leaves the unwritten
/// jobs in `pending/`, so re-draining resumes exactly where it stopped.
pub struct CheckpointQueue {
    pending: PathBuf,
    done: PathBuf,
    seq: u64,
}

impl CheckpointQueue {
    /// Mount (or re-mount) the checkpoint queue rooted at `root`, creating the
    /// `pending/` and `done/` directories if absent. Re-mounting an existing
    /// root preserves any jobs still in `pending/` — that is the resume path.
    pub fn mount(root: &Path) -> Result<Self, std::io::Error> {
        let pending = root.join("pending");
        let done = root.join("done");
        std::fs::create_dir_all(&pending)?;
        std::fs::create_dir_all(&done)?;
        Ok(Self {
            pending,
            done,
            seq: 0,
        })
    }

    /// Enqueue one job: write the payload to a uniquely-named file in
    /// `pending/`. The filename is zero-padded sequence + a uuid so the drain
    /// order is stable and two enqueues never collide.
    pub fn send(&mut self, payload: &PumpJobPayload) -> Result<(), std::io::Error> {
        let name = format!("{:016}-{}.json", self.seq, uuid::Uuid::new_v4());
        self.seq += 1;
        let body = serde_json::to_vec(payload)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        // Write to a tmp sibling then rename, so a crash never leaves a
        // half-written job visible in pending/ (atomic-publish, maildir-style).
        let tmp = self.pending.join(format!(".tmp-{name}"));
        std::fs::write(&tmp, &body)?;
        std::fs::rename(&tmp, self.pending.join(&name))?;
        Ok(())
    }

    /// The sorted list of pending job filenames (drain order).
    pub fn pending_jobs(&self) -> Result<Vec<PathBuf>, std::io::Error> {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(&self.pending)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("json"))
            .collect();
        entries.sort();
        Ok(entries)
    }

    /// Read one job's payload from its file.
    pub fn read_job(&self, path: &Path) -> Result<PumpJobPayload, std::io::Error> {
        let bytes = std::fs::read(path)?;
        serde_json::from_slice(&bytes)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    /// Enqueue one four-noun item job (the same atomic-publish semantics as
    /// [`send`], for the four-noun [`PalaceItemJobPayload`]).
    ///
    /// [`send`]: CheckpointQueue::send
    pub fn send_item(&mut self, payload: &PalaceItemJobPayload) -> Result<(), std::io::Error> {
        let name = format!("{:016}-{}.json", self.seq, uuid::Uuid::new_v4());
        self.seq += 1;
        let body = serde_json::to_vec(payload)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        let tmp = self.pending.join(format!(".tmp-{name}"));
        std::fs::write(&tmp, &body)?;
        std::fs::rename(&tmp, self.pending.join(&name))?;
        Ok(())
    }

    /// Read one four-noun item job's payload from its file.
    pub fn read_item_job(&self, path: &Path) -> Result<PalaceItemJobPayload, std::io::Error> {
        let bytes = std::fs::read(path)?;
        serde_json::from_slice(&bytes)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    /// Mark a job complete by moving its file from `pending/` to `done/`, so a
    /// resume never re-processes it.
    pub fn complete(&self, path: &Path) -> Result<(), std::io::Error> {
        let name = path.file_name().expect("job path has a filename");
        std::fs::rename(path, self.done.join(name))
    }
}
