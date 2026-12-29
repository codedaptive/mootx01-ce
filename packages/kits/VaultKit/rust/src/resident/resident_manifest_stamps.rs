//! `ResidentManifestStamps`: the export-manifest stamps one resident cycle has
//! earned (S-36), and the manifest reads and writes around them.

use std::collections::BTreeMap;

use super::manifest_failure::ManifestFailure;
use super::manifest_failure_line::manifest_failure_line;
use super::resident_vault_files::ResidentVaultFiles;
use crate::canonical_batch::canonical_batch;
use crate::canonical_index::CanonicalIndex;
use crate::vault_export_manifest::VaultExportManifest;
use crate::vault_export_manifest_entry::VaultExportManifestEntry;

/// The stamps one resident cycle has earned, as Swift's `ResidentManifestStamps`.
///
/// A cycle stamps a path when it sets that path's baseline, and commits its
/// stamps once, after its baselines are set. Before a cycle writes a path (an
/// export's vault write or an import's estate write) it pre-clears that path's
/// row id, so a crash inside the cycle leaves the path with no usable stamp
/// once the pre-clear is written. Manifest failures are logged, never
/// returned: a vault the manifest cannot be written in still syncs, and its
/// paths keep any stamp the manifest already holds, or read as stampless on
/// the next restart when it holds none. A stamp's hash never stands in for
/// reading the file (S-545).
///
/// Times are the service clock's epoch milliseconds; the manifest takes whole
/// seconds, the floor of each.
#[derive(Default)]
pub(super) struct ResidentManifestStamps {
    /// Each stamp's vault-relative path and entry, in the order stamped.
    entries: Vec<(String, VaultExportManifestEntry)>,
}

impl ResidentManifestStamps {
    /// Stamp `path` with the SHA-256 of `vault_text` and the row the baseline's estate body came from.
    pub(super) fn stamp(&mut self, path: &str, vault_text: &str, drawer_id: Option<String>) {
        self.entries.push((
            path.to_owned(),
            VaultExportManifestEntry::new(VaultExportManifestEntry::sha256_hex(vault_text), drawer_id),
        ));
    }

    /// Merge this cycle's stamps into the vault's manifest; nothing is written
    /// when there are none. Canonically equivalent paths (`canonical_key`) are
    /// one stamp under the first path stamped, holding the last stamp.
    pub(super) fn commit(&self, files: &dyn ResidentVaultFiles, now_ms: i64) {
        merge(&canonical_batch(self.entries.iter().cloned()), files, now_ms, ManifestFailure::StampMerge, &mut log_to_stderr);
    }

    /// Clear the row id of each path in `texts` (path to the text about to be
    /// written or imported, a batch its callers collapse with `canonical_batch`)
    /// before a cycle writes it. A path keeps the current manifest hash of the
    /// entry whose key is canonically equivalent to it when there is one, else
    /// takes the hash of its text; a manifest that cannot be read logs one
    /// line to stderr and counts as one with no entries.
    pub(super) fn preclear(texts: &BTreeMap<String, String>, files: &dyn ResidentVaultFiles, now_ms: i64) {
        Self::preclear_logging(texts, files, now_ms, &mut log_to_stderr);
    }

    /// As `preclear`, handing each failure line to `log` instead of stderr.
    pub(super) fn preclear_logging(
        texts: &BTreeMap<String, String>,
        files: &dyn ResidentVaultFiles,
        now_ms: i64,
        log: &mut dyn FnMut(&str),
    ) {
        if texts.is_empty() {
            return;
        }
        let current = match files.read_manifest() {
            Ok(manifest) => manifest.map(|manifest| manifest.files).unwrap_or_default(),
            Err(error) => {
                log(&manifest_failure_line(ManifestFailure::PreClearRead, &error));
                Default::default()
            }
        };
        let current_keys = CanonicalIndex::new(current.keys());
        let cleared = texts
            .iter()
            .map(|(path, text)| {
                let sha256 = current_keys
                    .stored_key(path)
                    .and_then(|key| current.get(key))
                    .map_or_else(|| VaultExportManifestEntry::sha256_hex(text), |entry| entry.sha256.clone());
                (path.clone(), VaultExportManifestEntry::new(sha256, None))
            })
            .collect();
        merge(&cleared, files, now_ms, ManifestFailure::PreClearMerge, log);
    }

    /// The vault's manifest for the startup restart decision; `None`, so that
    /// every path is stampless, when there is none or it cannot be read.
    pub(super) fn read_for_restart(files: &dyn ResidentVaultFiles) -> Option<VaultExportManifest> {
        files.read_manifest().unwrap_or_else(|error| {
            log_to_stderr(&manifest_failure_line(ManifestFailure::RestartRead, &error));
            None
        })
    }
}

fn merge(
    stamps: &BTreeMap<String, VaultExportManifestEntry>,
    files: &dyn ResidentVaultFiles,
    now_ms: i64,
    failure: ManifestFailure,
    log: &mut dyn FnMut(&str),
) {
    if stamps.is_empty() {
        return;
    }
    if let Err(error) = files.merge_manifest(stamps, now_ms.div_euclid(1000)) {
        log(&manifest_failure_line(failure, &error));
    }
}

/// The production log sink: one line to stderr.
fn log_to_stderr(line: &str) {
    eprintln!("{line}");
}
