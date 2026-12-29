// verify_migration.rs: recalls each corpus entry from the estate to verify a migration.

use crate::coordinator::{EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;
use locus_kit::filter::{Filter, RecallFrame};

use super::{ExternalCorpus, MigrationDivergence, MigrationVerification};

/// Verify migration fidelity by recalling each corpus entry from
/// the estate. Returns `Identical` when every participating entry
/// appears in its recall results; returns `Diverged` with a list of
/// missing entries otherwise.
///
/// Each entry is recalled using a content-match filter chain against
/// the estate. A content-match recall returns any drawer whose content
/// contains the entry's text. Entries whose content is blank after
/// trimming are skipped and do not contribute to the `Diverged` list.
pub fn verify_migration(
    coord: &EstateCoordinator,
    estate: &EstateHandle,
    corpus: &ExternalCorpus,
    now_ms: i64,
) -> Result<MigrationVerification, VerbDispatchError> {
    // Validate the handle up front. An empty corpus on a stale
    // handle should surface EstateNotOpen, not Identical.
    coord.estate_for(estate).map_err(|_| VerbDispatchError::EstateNotOpen {
        estate_uuid: estate.estate_uuid,
    })?;

    let mut divergences: Vec<MigrationDivergence> = Vec::new();

    for entry in &corpus.entries {
        if entry.content.trim().is_empty() {
            continue;
        }
        // Build a content-match recall frame for this entry. Imported drawers are
        // unconfirmed by default and queryable by content substring.
        let frame = RecallFrame::new(vec![
            Filter::ContentMatches(entry.content.clone()),
            Filter::Unconfirmed,
        ]);
        let found = match coord.recall(estate, frame, now_ms) {
            Ok(ref drawers) => !drawers.is_empty(),
            Err(_) => false,
        };
        if !found {
            divergences.push(MigrationDivergence::new(
                &entry.id,
                "not found in recall results",
            ));
        }
    }

    if divergences.is_empty() {
        Ok(MigrationVerification::Identical)
    } else {
        Ok(MigrationVerification::Diverged(divergences))
    }
}
