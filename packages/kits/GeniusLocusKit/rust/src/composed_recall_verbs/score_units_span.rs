// EstateCoordinator::score_units_span: the span column over every member.

use crate::composed_recall_operators::{self as ops, ComposedUnit, ScoreAggregate, ScoreSignal};
use crate::coordinator::{EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;

use super::ids::member_ids;

impl EstateCoordinator {
    /// The `span` column: `span_scores` over every member, aggregated per unit
    /// by `aggregate`; a member with no span rows scores 0. `None` when no
    /// span encoder is registered: the column is absent.
    pub fn score_units_span(
        &self,
        handle: &EstateHandle,
        units: &[ComposedUnit],
        query: &str,
        aggregate: ScoreAggregate,
    ) -> Result<Option<Vec<ComposedUnit>>, VerbDispatchError> {
        let Some(scores) = self.span_scores(handle, &member_ids(units), query)? else { return Ok(None) };
        Ok(Some(ops::score_units(units, ScoreSignal::Span, &scores, aggregate)))
    }
}
