use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::{Filter, RecallFrame};
use neuron_kit::{anticipate, ActionObservation, ActionPrediction};

use crate::error::{RecipeRunError, SubstrateError};

/// Drop the confirmation-level filters (`UserConfirmed` / `AutomatedConfirmedOnly`
/// / `Unconfirmed`) from a chain — the recipe re-adds exactly one per recall,
/// so a caller-supplied confirmation filter must not survive to conflict.
pub(super) fn without_confirmation_level(chain: &[Filter]) -> Vec<Filter> {
    chain
        .iter()
        .filter(|f| {
            !matches!(
                f,
                Filter::UserConfirmed | Filter::AutomatedConfirmedOnly | Filter::Unconfirmed
            )
        })
        .cloned()
        .collect()
}

/// Learn from the recalled memories which capture channels (actions) reach
/// `target_outcome` (a content-kind raw value), top `k` with at least
/// `min_observations` seen. Unions a confirmed recall (successes) and an
/// unconfirmed recall (non-successes) under the caller's scope so the learned
/// success rate differentiates. Read-only; recall failure →
/// `RecipeRunError::Substrate`.
pub fn run_anticipate(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    frame: RecallFrame,
    target_outcome: u8,
    k: usize,
    min_observations: u32,
    now: i64,
) -> Result<Vec<ActionPrediction>, RecipeRunError> {
    let base = without_confirmation_level(&frame.filter_chain);

    let mut confirmed_frame = frame.clone();
    confirmed_frame.filter_chain = {
        let mut c = base.clone();
        c.push(Filter::UserConfirmed);
        c
    };
    let mut unconfirmed_frame = frame.clone();
    unconfirmed_frame.filter_chain = {
        let mut c = base;
        c.push(Filter::Unconfirmed);
        c
    };

    let confirmed = coord
        .recall(handle, confirmed_frame, now)
        .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;
    let unconfirmed = coord
        .recall(handle, unconfirmed_frame, now)
        .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;

    // success is user confirmation. The two recalls are disjoint (confirmation
    // ≥ 1 vs == 0), so no row is counted twice.
    let observations: Vec<ActionObservation> = confirmed
        .iter()
        .chain(unconfirmed.iter())
        .map(|d| ActionObservation {
            action: d.capture_channel().raw_value() as u8,
            outcome: d.content_kind().raw_value() as u8,
            success: d.is_user_confirmed(),
        })
        .collect();

    Ok(anticipate(
        &observations,
        target_outcome,
        k,
        min_observations,
    ))
}
