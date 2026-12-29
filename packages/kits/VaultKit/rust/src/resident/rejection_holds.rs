//! `RejectionHolds`: vault paths the inbound screen rejected, held against
//! export while the rejection stands.

use std::collections::{HashMap, HashSet};

/// Rejected vault paths, each with the digest of its last readable rejected
/// text (`None` while no read has succeeded). The digest is opaque: the caller
/// computes it.
#[derive(Debug, Clone, Default)]
pub struct RejectionHolds {
    held: HashMap<String, Option<String>>,
}

impl RejectionHolds {
    /// Commit one completed screen. `scope` is the screened scope (`None` for
    /// the whole vault), `screened` the paths of the notes screened and
    /// `survivors` the paths that passed; the rest of `screened` is rejected.
    ///
    /// Every path in scope (every held path, for the whole vault) that was not
    /// rejected is released. Each rejected path, in ascending order, is read
    /// through `read_digest` and returned when the caller should record a
    /// blocked import: when its path first becomes held, and again each time
    /// its known digest changes. A readable digest replaces the known one; a
    /// failed read keeps the hold and any known digest, and holds a new path
    /// with no digest.
    pub fn apply_screen(
        &mut self,
        scope: Option<&HashSet<String>>,
        screened: &HashSet<String>,
        survivors: &HashSet<String>,
        mut read_digest: impl FnMut(&str) -> Option<String>,
    ) -> Vec<String> {
        let mut rejected: Vec<&String> = screened.difference(survivors).collect();
        rejected.sort();
        let released: Vec<String> = match scope {
            Some(scope) => scope.iter().cloned().collect(),
            None => self.held.keys().cloned().collect(),
        };
        for path in released.iter().filter(|path| !screened.contains(*path) || survivors.contains(*path)) {
            self.held.remove(path);
        }
        let mut recorded = Vec::new();
        for path in rejected {
            let digest = read_digest(path);
            let known = self.held.get(path);
            let record = match (&digest, known) {
                (Some(digest), Some(Some(known))) => digest != known,
                // Recovering a first unreadable digest does not establish a
                // different rejected text, so the standing hold records once.
                _ => known.is_none(),
            };
            if record {
                recorded.push(path.clone());
            }
            match digest {
                Some(digest) => {
                    self.held.insert(path.clone(), Some(digest));
                }
                None => {
                    self.held.entry(path.clone()).or_insert(None);
                }
            }
        }
        recorded
    }

    /// Release the hold on `path`.
    pub fn release(&mut self, path: &str) {
        self.held.remove(path);
    }

    /// The paths export leaves untouched while their rejection stands.
    pub fn withholding_paths(&self) -> HashSet<String> {
        self.held.keys().cloned().collect()
    }
}
