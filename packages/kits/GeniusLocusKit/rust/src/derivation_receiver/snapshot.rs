//! `snapshot`: the source snapshot a received result is checked against.

use crate::derivations::{DerivationIdentity, DerivationResult, DerivationSourceSnapshot, SourceRevision};
use crate::lattice_suggestion_adapter::LatticeSuggestionAdapter;
use persistence_kit::{StorageRow, TypedValue};
use super::fields::{text, number};

pub(super) fn snapshot(result: &DerivationResult, source_id: &str, row: &StorageRow) -> Option<DerivationSourceSnapshot> {
    if result.work_key.task_id == LatticeSuggestionAdapter::TASK_ID {
        return LatticeSuggestionAdapter::snapshot(&result.work_key.source_revision.estate_id,source_id,row);
    }
    let content = text(row,"content")?;
    let adjective = number(row,"adjectiveBitmap")?;
    let operational = number(row,"operationalBitmap")?;
    let state = locus_kit::adjectives::State::from_raw(adjective & 63);
    let tier = (adjective >> 6) & 63;
    let eligible = matches!(row.get("tombstonedAt"),None|Some(TypedValue::Null))
        && (state.is_cluster_a() || state == locus_kit::adjectives::State::Superseded)
        && (tier == 0 || tier == 16);
    let revision = SourceRevision::new(&result.work_key.source_revision.estate_id,source_id,
        DerivationIdentity::content_digest(content), format!("content-kind:{}",(operational >> 6) & 63));
    Some(DerivationSourceSnapshot::new(revision,content,eligible,eligible))
}
