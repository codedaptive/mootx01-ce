// bias/learned_preference.rs
//
// The `learned_preference` function.

use std::collections::HashMap;
use crate::tournament::{bradley_terry, PairwiseOutcome, TournamentError};

use super::{PREFERENCE_BASELINE, MAX_PREFERENCE_ROOMS, PreferenceStrength};

/// Fit a Bradley-Terry preference over rooms from per-room curation records
/// `(label, endorsements, dismissals)`, re-centred on a neutral baseline and
/// returned strongest first (ties by ascending label). Empty input ⇒ empty.
///
/// The anchor reduction: every room competes against one shared neutral
/// baseline, beating it once per endorsement and losing once per dismissal,
/// with a uniform +1 pseudo-win added in EACH direction between every room and
/// the baseline. That symmetric prior makes the directed win graph strongly
/// connected — so the fit is finite even for a one-sided room and
/// `DisconnectedComparisonGraph` cannot arise — and shrinks little-curated
/// rooms toward the baseline. The baseline's fitted strength is subtracted from
/// every room so the baseline reads exactly 0.
///
/// Returns `Err(TournamentError::SelfPairing)` only if a room is literally
/// named the baseline sentinel.
/// `now_epoch_secs` is forwarded unchanged to the fitter's telemetry.
pub fn learned_preference(
    records: &[(String, i64, i64)],
    now_epoch_secs: f64,
) -> Result<Vec<PreferenceStrength>, TournamentError> {
    if records.is_empty() {
        return Ok(Vec::new());
    }
    // Bound the dense fitter: reject an over-large competitor set rather than
    // allocate O(n²) matrices and run O(n²) sweeps over it (DoS guard).
    if records.len() > MAX_PREFERENCE_ROOMS {
        return Err(TournamentError::TooManyCompetitors(records.len()));
    }

    // Build the anchor-reduction tally. Each room vs the baseline:
    //   +1 pseudo-win each direction, +endorsements room-beats-baseline,
    //   +dismissals baseline-beats-room.
    //
    // Guard: clamp endorsements and dismissals to ≥ 0 before adding the +1
    // prior. Curation counts are stored as i64 and should always be
    // non-negative, but corrupted records could produce negative values. A
    // negative + 1 still yields a negative PairwiseOutcome count (contributing
    // no tally weight per the tournament spec), silently defeating the neutral
    // prior and potentially producing NaN/Inf BT scores. Clamping to
    // max(0, x) + 1 ensures the minimum effective count is always 1 (the
    // prior alone), so every room has at least one win and one loss against
    // the baseline regardless of data quality.
    let mut outcomes: Vec<PairwiseOutcome> = Vec::with_capacity(records.len() * 2);
    for (label, endorsements, dismissals) in records {
        if label == PREFERENCE_BASELINE {
            return Err(TournamentError::SelfPairing(
                PREFERENCE_BASELINE.to_string(),
            ));
        }
        outcomes.push(PairwiseOutcome::new(
            label,
            PREFERENCE_BASELINE,
            (*endorsements).max(0) + 1,
        ));
        outcomes.push(PairwiseOutcome::new(
            PREFERENCE_BASELINE,
            label,
            (*dismissals).max(0) + 1,
        ));
    }

    // Surface the gated fitter (I-17).
    let fitted = bradley_terry(&outcomes, now_epoch_secs)?;

    // Re-centre on the baseline's fitted strength.
    let baseline_strength = fitted
        .iter()
        .find(|s| s.competitor_id == PREFERENCE_BASELINE)
        .map(|s| s.strength)
        .unwrap_or(0.0);
    // Aggregate duplicate labels by summing their counts. The Bradley-Terry
    // fitter treats repeated records of one label as a single competitor
    // (identity is the label), so the per-label counts are the totals across
    // those records. A plain `.collect()` here would silently keep only the
    // last duplicate; summing matches the fitter's own competitor aggregation.
    let mut counts: HashMap<&str, (i64, i64)> = HashMap::new();
    for (l, e, d) in records {
        let entry = counts.entry(l.as_str()).or_insert((0, 0));
        entry.0 += *e;
        entry.1 += *d;
    }

    let mut rooms: Vec<PreferenceStrength> = fitted
        .iter()
        .filter(|s| s.competitor_id != PREFERENCE_BASELINE)
        .map(|s| {
            let (endorsements, dismissals) =
                *counts.get(s.competitor_id.as_str()).unwrap_or(&(0, 0));
            PreferenceStrength {
                label: s.competitor_id.clone(),
                strength: s.strength - baseline_strength,
                confidence_low: s.confidence_low - baseline_strength,
                confidence_high: s.confidence_high - baseline_strength,
                endorsements,
                dismissals,
            }
        })
        .collect();
    rooms.sort_by(|a, b| {
        b.strength
            .partial_cmp(&a.strength)
            .unwrap_or(std::cmp::Ordering::Equal) // descending strength
            .then_with(|| a.label.cmp(&b.label)) // ties: ascending label
    });
    Ok(rooms)
}
