//! The composed-recall executor's entry point and its threshold refusal.

use genius_locus_kit::composed_recall_operators::{
    self as ops, ComposedRecallError, ComposedUnit, ScoreSignal, SequenceKey, SplitRule,
};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::RecallFrame;
use locus_kit::tunnel_operational::TunnelKind;

use crate::error::{RecipeError, RecipeRunError};

use super::gather_ids::gather_ids;
use super::id_set_algebra::{intersection, union};
use super::refuse::refuse;
use super::substrate::substrate;
use super::{
    validate, ComposedRecallRequest, ComposedRecallResult, ComposedRecallTrace, ComposedSequence, GatherCombine,
};

// MARK: - Run

/// Run one composed recall. See the module comment for the slots. `now`
/// (epoch milliseconds) is the caller's instant: a search source's GLK recall
/// and the `fact` column's fact-to-memory read run at it.
///
/// Errors: `RecipeRunError::Recipe(RecipeError::InvalidConfiguration)` for a
/// refused configuration (before any read, or at the threshold when a
/// requested column's source is not registered);
/// `RecipeRunError::Substrate` naming the GLK verb that failed.
pub fn run_composed_recall(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    request: &ComposedRecallRequest,
    now: i64,
) -> Result<ComposedRecallResult, RecipeRunError> {
    let config = &request.config;
    validate(config, request.as_of).map_err(RecipeRunError::Recipe)?;

    // GATHER: one id list per source, combined by set algebra only.
    let mut gathered: Option<Vec<String>> = None;
    for source in &config.gather {
        let scope = if config.combine == GatherCombine::Feed { gathered.as_deref() } else { None };
        let ids = gather_ids(coord, handle, source, scope, request, now)?;
        gathered = Some(match gathered {
            None => ids,
            Some(previous) => match config.combine {
                GatherCombine::Union => union(&previous, &ids),
                GatherCombine::Intersect => intersection(&previous, &ids),
                GatherCombine::Feed => ids,
            },
        });
    }
    let ids = gathered.unwrap_or_default();

    // BOUND and SEQUENCE.
    let rows = coord.bound_rows(handle, &ids, &request.filter).map_err(|e| substrate("bound_rows", e))?;
    let tunnel_kinds = sequence_tunnel_kinds(&config.sequence);
    let tunnels = if tunnel_kinds.is_empty() {
        Vec::new()
    } else {
        let row_ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
        coord.tunnels_among(handle, &row_ids, &tunnel_kinds).map_err(|e| substrate("tunnels_among", e))?
    };
    let ordered = ops::order(&rows, config.sequence.key, &tunnels, false);
    let split = ops::split(&ordered, config.sequence.split, &tunnels);
    let mut units = ops::order_units(&split, config.sequence.unit_order, config.sequence.newest_first);

    // SELECT: one column per requested signal, then membership, revisions, pick.
    let mut absent: Vec<ScoreSignal> = Vec::new();
    let aggregate = config.select.aggregate;
    for &signal in &config.select.score {
        let scored: Option<Vec<ComposedUnit>> = match signal {
            ScoreSignal::Bm25 => coord
                .score_units_bm25(handle, &units, &config.query, aggregate)
                .map_err(|e| substrate("score_units_bm25", e))?,
            ScoreSignal::Span => coord
                .score_units_span(handle, &units, &config.query, aggregate)
                .map_err(|e| substrate("score_units_span", e))?,
            ScoreSignal::Fact => Some(
                coord
                    .score_units_fact_at(handle, &units, &config.query, aggregate, now)
                    .map_err(|e| substrate("score_units_fact_at", e))?,
            ),
        };
        match scored {
            Some(scored) => units = scored,
            None => absent.push(signal),
        }
    }
    let kept = ops::threshold(&units, &config.select.thresholds, request.as_of)
        .map_err(|e| RecipeRunError::Recipe(refusal(e)))?;
    let revised = if config.select.revisions {
        coord.apply_revisions(handle, &kept).map_err(|e| substrate("apply_revisions", e))?
    } else {
        kept.clone()
    };
    // `validate` admits only positive counts, so the casts below are exact.
    let picked = ops::pick(&revised, config.select.pick, config.limit as usize);

    // RETURN: the only body read.
    let frame = RecallFrame::new(vec![request.filter.clone()]);
    let hydration = coord
        .hydrate_units(handle, &picked, &frame, config.unit_budget_chars as usize)
        .map_err(|e| substrate("hydrate_units", e))?;
    Ok(ComposedRecallResult {
        units: hydration.units,
        withheld: hydration.withheld,
        absent_signals: absent,
        trace: ComposedRecallTrace {
            gathered: ids.len(),
            bounded: rows.len(),
            units: split.len(),
            after_threshold: kept.len(),
            picked: picked.len(),
        },
    })
}

/// The refusal for a threshold the GLK operator refused.
fn refusal(error: ComposedRecallError) -> RecipeError {
    match error {
        ComposedRecallError::AbsentColumn { signal } => refuse(
            "select.thresholds",
            format!("reads the `{}` column, which a unit does not carry (its source is not registered)", signal.name()),
        ),
        ComposedRecallError::TimeWindowWithoutAsOf => {
            refuse("select.thresholds", "a time-window threshold needs an as_of")
        }
    }
}

/// The tunnel kinds the sequence slot reads: a chain-position key's kind and
/// a chain-break split's kind.
fn sequence_tunnel_kinds(sequence: &ComposedSequence) -> Vec<TunnelKind> {
    let mut kinds: Vec<TunnelKind> = Vec::new();
    if let SequenceKey::ChainPosition { kind } = sequence.key {
        kinds.push(kind);
    }
    if let SplitRule::ChainBreak { kind } = sequence.split {
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    kinds
}
