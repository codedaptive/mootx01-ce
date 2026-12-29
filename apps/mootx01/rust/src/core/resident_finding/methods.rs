//! `ResidentFinding`'s classification and the lines the upgrade prints.

use std::path::Path;

use crate::core::resident_marker::ResidentMarker;

use super::ResidentFinding;

/// Said instead of why the daemon was not stopped when the parent upgrade
/// has already stopped it itself.
const HELD: &str = "the upgrade stopped the daemon before placing binaries and restarts it when it finishes";

impl ResidentFinding {
    /// True only for `Live`.
    pub fn serves_estate(&self) -> bool {
        matches!(self, Self::Live { .. })
    }

    /// Classify a marker from what was read: whether the file exists, its
    /// text (None when unreadable), and the liveness check for a marker that
    /// carries a start token.
    pub fn classify(file_exists: bool, text: Option<&str>, is_live: impl Fn(&ResidentMarker) -> bool) -> Self {
        if !file_exists {
            return Self::MarkerAbsent;
        }
        let Some(marker) = text.and_then(ResidentMarker::parse) else { return Self::MarkerUnreadable };
        if marker.start_token.is_none() {
            return Self::MarkerWithoutToken { pid: marker.pid };
        }
        if is_live(&marker) { Self::Live { pid: marker.pid } } else { Self::NotLive { pid: marker.pid } }
    }

    /// The finding for the marker at `pid_path`, with liveness decided by
    /// `ResidentMarker::names_live_resident`.
    pub fn read(pid_path: &Path) -> Self {
        Self::classify(
            pid_path.exists(),
            std::fs::read_to_string(pid_path).ok().as_deref(),
            ResidentMarker::names_live_resident,
        )
    }

    /// The line the upgrade prints when its quiesce does not stop the daemon
    /// because no resident serves the estate: the marker's finding, then why
    /// the daemon was not stopped. With `held_by_upgrade` the parent upgrade
    /// has already stopped the daemon itself, and the line says so instead.
    /// A None or `Live` finding carries no marker detail, so it has no
    /// finding phrase.
    pub fn not_serving_line(finding: Option<&Self>, held_by_upgrade: bool) -> String {
        let Some(phrase) = finding.and_then(Self::marker_phrase) else {
            let reason = if held_by_upgrade { HELD } else { "no live resident serves this estate, so the daemon was not stopped" };
            return format!("  resident check: {reason}");
        };
        if held_by_upgrade {
            return format!("  resident check: {phrase}; {HELD}");
        }
        if let Some(Self::MarkerWithoutToken { .. }) = finding {
            return format!("  resident check: {phrase}, so it names no live resident; the daemon was not stopped");
        }
        format!("  resident check: {phrase}; no resident serves this estate, so the daemon was not stopped")
    }

    /// What the marker says, for every finding but `Live`.
    fn marker_phrase(&self) -> Option<String> {
        match self {
            Self::Live { .. } => None,
            Self::MarkerAbsent => Some("estate.pid is absent".into()),
            Self::MarkerUnreadable => Some("estate.pid names no pid".into()),
            Self::MarkerWithoutToken { pid } => Some(format!("estate.pid names pid {pid} with no start token")),
            Self::NotLive { pid } => Some(format!(
                "estate.pid names pid {pid}, which is not a live mootx01 process with the recorded start token"
            )),
        }
    }
}

#[cfg(test)]
#[path = "methods_tests.rs"]
mod tests;
