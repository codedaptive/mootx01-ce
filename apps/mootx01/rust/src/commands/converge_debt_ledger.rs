//! commands/converge_debt_ledger.rs — the durable convergence debt record:
//! `upgrade-owed.json` in the estate's directory (beside `estate.pid`). The
//! Swift port's `ConvergeDebtLedger` reads and writes the same bytes:
//! `{"owed":{<step>:[<item>,...]},"version":1}`, compact, keys sorted, items
//! ascending, no trailing newline.
//!
//! Every write goes to a temporary file in the same directory, is fsynced,
//! renamed over the record and the directory fsynced (Unix only), so a crash leaves
//! either the old record or the new one, never a torn file.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::converge_debt_recording::ConvergeDebtRecording;
use super::os_error_text::os_error_text;

/// The debt record of one estate, kept in `file`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConvergeDebtLedger {
    /// The record: `upgrade-owed.json` in the estate's directory.
    pub file: PathBuf,
}

/// The record on disk. Fields serialize in declaration order, which is the
/// sorted key order the format requires.
#[derive(Serialize, Deserialize)]
struct Record {
    owed: BTreeMap<String, BTreeSet<String>>,
    version: i64,
}

impl ConvergeDebtLedger {
    /// The record's file name.
    pub const FILE_NAME: &'static str = "upgrade-owed.json";

    /// The ledger whose record is `upgrade-owed.json` in `estate_directory`.
    pub fn new(estate_directory: &Path) -> Self {
        Self { file: estate_directory.join(Self::FILE_NAME) }
    }

    /// The debt by step; `None` (no file) owes nothing. Bytes that are not a
    /// version-1 debt record are an error starting `upgrade-owed.json is unreadable: `.
    pub fn decode(data: Option<&[u8]>) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
        let Some(data) = data else { return Ok(BTreeMap::new()) };
        let record: Record = serde_json::from_slice(data).map_err(|e| unreadable(&e.to_string()))?;
        if record.version != 1 {
            return Err(unreadable(&format!("version {} is not 1", record.version)));
        }
        Ok(record.owed)
    }

    /// The record's bytes for `owed`: compact, keys sorted, items ascending.
    pub fn encode(owed: &BTreeMap<String, BTreeSet<String>>) -> Vec<u8> {
        // A record of strings and an integer always encodes.
        serde_json::to_vec(&Record { owed: owed.clone(), version: 1 }).unwrap_or_default()
    }

    /// The record's bytes; `None` only when the file does not exist, any other failure is unreadable.
    fn read(&self) -> Result<Option<Vec<u8>>, String> {
        match fs::read(&self.file) {
            Ok(data) => Ok(Some(data)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(unreadable(&os_error_text(&error))),
        }
    }

    fn directory(&self) -> &Path {
        self.file.parent().unwrap_or(Path::new("."))
    }

    /// Replace the record with `data` through a synced temporary file.
    fn store(&self, data: &[u8]) -> Result<(), String> {
        let temporary = self.directory().join(format!(".{}.{}.tmp", Self::FILE_NAME, uuid::Uuid::new_v4()));
        let file = create_exclusive(&temporary).map_err(|e| e.to_string())?;
        if let Err(error) = write_synced(file, data).and_then(|()| fs::rename(&temporary, &self.file)) {
            let _ = fs::remove_file(&temporary);
            return Err(error.to_string());
        }
        sync_directory(self.directory())
    }

    /// Remove the record; an absent record is already removed.
    fn remove(&self) -> Result<(), String> {
        match fs::remove_file(&self.file) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error.to_string()),
            _ => sync_directory(self.directory()),
        }
    }
}

impl ConvergeDebtRecording for ConvergeDebtLedger {
    fn owed(&self, step: &str) -> Result<BTreeSet<String>, String> {
        Ok(Self::decode(self.read()?.as_deref())?.remove(step).unwrap_or_default())
    }

    /// A malformed or unreadable record is replaced by this step's entry alone.
    fn record(&self, step: &str, owes: &BTreeSet<String>) -> Result<(), String> {
        let mut all = self.read().and_then(|data| Self::decode(data.as_deref())).unwrap_or_default();
        all.insert(step.to_owned(), owes.clone());
        self.store(&Self::encode(&all))
    }

    /// Removes the file when no step is left, or when the record is malformed or unreadable.
    fn clear(&self, step: &str) -> Result<(), String> {
        let Ok(mut all) = self.read().and_then(|data| Self::decode(data.as_deref())) else { return self.remove() };
        if all.remove(step).is_none() {
            return Ok(());
        }
        if all.is_empty() { self.remove() } else { self.store(&Self::encode(&all)) }
    }
}

fn unreadable(reason: &str) -> String {
    format!("{} is unreadable: {reason}", ConvergeDebtLedger::FILE_NAME)
}

/// A new file at `path` that no other file stood at; on Unix readable by its owner only (mode 0600).
fn create_exclusive(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}

/// Write all of `data` and fsync; the file closes before it is renamed.
fn write_synced(mut file: File, data: &[u8]) -> io::Result<()> {
    file.write_all(data)?;
    file.sync_all()
}

/// Fsync `directory` so a rename or unlink in it is durable.
#[cfg(unix)]
fn sync_directory(directory: &Path) -> Result<(), String> {
    File::open(directory).and_then(|d| d.sync_all()).map_err(|e| e.to_string())
}

/// Off Unix the directory is not synced: std cannot open a Windows directory as a file to sync it.
#[cfg(not(unix))]
fn sync_directory(_: &Path) -> Result<(), String> {
    Ok(())
}

#[cfg(test)]
#[path = "converge_debt_ledger_tests.rs"]
mod tests;
