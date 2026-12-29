//! One gather source's ids.

use genius_locus_kit::composed_recall_operators::CHAIN_WALK_CEILING;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
};
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};

use crate::error::RecipeRunError;

use super::id_set_algebra::{distinct, intersection};
use super::substrate::substrate;
use super::{ComposedRecallRequest, GatherSource};

// MARK: - Gather

/// One source's ids. A search runs the door as a GLK recall under the
/// request's filter (plus `Filter::IdIn(scope)` under feed) with a body-free
/// frame; a chain walk under feed keeps only the ids `scope` holds. Ids are
/// kept once each (case-insensitively), in the order the verb returned them.
pub(super) fn gather_ids(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    source: &GatherSource,
    scope: Option<&[String]>,
    request: &ComposedRecallRequest,
    now: i64,
) -> Result<Vec<String>, RecipeRunError> {
    match source {
        GatherSource::Search { door, query, limit } => {
            let limit = *limit as usize;
            let mut chain = vec![request.filter.clone()];
            if let Some(scope) = scope {
                chain.push(Filter::IdIn(scope.to_vec()));
            }
            let mut frame = RecallFrame::new(chain);
            frame.hydration_level = HydrationLevel::BitmapOnly;
            frame.limit = Some(limit);
            frame.ordering = Ordering::ByEventTimeDesc;
            let recall = GLKRecallRequest::new(
                frame,
                GLKRecallMode::UnionBest,
                GLKRecallScoring::MatrixAware,
                limit,
                RecallFallbackPolicy::AllowDegraded,
                RecallOrigin::Internal,
            )
            .with_query_text(query.clone().unwrap_or_else(|| request.config.query.clone()))
            .with_door(door.clone());
            let result = coord.recall_scored(handle, recall, now).map_err(|e| substrate("recall", e))?;
            Ok(distinct(&result.hits.iter().map(|h| h.id.clone()).collect::<Vec<_>>()))
        }
        GatherSource::Chain { anchor_ids, kinds, direction, depth } => {
            let reached = coord
                .chain_walk(handle, anchor_ids, kinds, *direction, *depth as usize, CHAIN_WALK_CEILING)
                .map_err(|e| substrate("chain_walk", e))?;
            Ok(match scope {
                Some(scope) => intersection(&reached, scope),
                None => reached,
            })
        }
    }
}
