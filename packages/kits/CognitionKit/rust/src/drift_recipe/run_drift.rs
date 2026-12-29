use std::collections::{BTreeMap, BTreeSet};

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::RecallFrame;
use neuron_kit::{drift, DriftScore};

use crate::error::{RecipeRunError, SubstrateError};
use super::DriftOutput;

/// Build a Laplace-smoothed, Float32-renormalized probability distribution
/// over `vocab` from raw `counts`.
///
/// Smoothing strategy: add `EPSILON` to every bin in BOTH windows before
/// normalizing. This guarantees full shared support (no zero bins) so
/// `kl_divergence` never encounters a p>0, q=0 term that it skips, which
/// would otherwise let negative shared-bin terms dominate and produce KL < 0
/// (Gibbs' inequality violation).
///
/// `EPSILON = 0.5` (Jeffreys prior / Krichevsky–Trofimov estimator):
/// conservative enough not to swamp small counts; standard choice for
/// information-theoretic divergence on small multinomials.
///
/// Float32 renormalization: after computing ratios in f64 and casting to f32,
/// divide by the f32 sum to ensure ∑p = 1.0 exactly in f32. Without this,
/// accumulated rounding for N > 1 bins can leave the sum slightly off 1.0,
/// which the `drift` function's caller-is-responsible contract requires.
fn smoothed_distribution(
    vocab: &[String],
    counts: &BTreeMap<String, f64>,
    total: usize,
) -> Vec<f32> {
    const EPSILON: f64 = 0.5;
    let n = vocab.len() as f64;
    let smoothed_total = total as f64 + n * EPSILON;
    let dist: Vec<f32> = vocab
        .iter()
        .map(|k| {
            let raw = counts.get(k).copied().unwrap_or(0.0);
            ((raw + EPSILON) / smoothed_total) as f32
        })
        .collect();
    // Renormalize in f32 so ∑dist = 1.0 at Float32 precision.
    let sum: f32 = dist.iter().sum();
    dist.iter().map(|&v| v / sum).collect()
}

/// Measure room-distribution drift between drawers whose event time is before
/// `split_at` and those at/after it. A window with no drawers yields zero
/// drift (nothing to compare). Read-only; recall failure →
/// `RecipeRunError::Substrate`.
///
/// Split uses `event_time`, not `filed_at`; see the module docs.
pub fn run_drift(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    frame: RecallFrame,
    split_at: i64,
    now: i64,
) -> Result<DriftOutput, RecipeRunError> {
    let drawers = coord
        .recall(handle, frame, now)
        .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;

    let mut before: BTreeMap<String, f64> = BTreeMap::new();
    let mut after: BTreeMap<String, f64> = BTreeMap::new();
    let (mut bc, mut ac) = (0usize, 0usize);
    for d in &drawers {
        // Split on event_time, not filed_at.
        if d.event_time < split_at {
            *before.entry(d.parent_node_id.clone()).or_insert(0.0) += 1.0;
            bc += 1;
        } else {
            *after.entry(d.parent_node_id.clone()).or_insert(0.0) += 1.0;
            ac += 1;
        }
    }

    if bc == 0 || ac == 0 {
        return Ok(DriftOutput {
            drift: DriftScore {
                jensen_shannon: 0.0,
                kl_divergence: 0.0,
            },
            before_count: bc,
            after_count: ac,
        });
    }

    // Shared support across both windows. BTreeSet keeps bin order deterministic.
    let mut vocab: BTreeSet<String> = BTreeSet::new();
    for k in before.keys().chain(after.keys()) {
        vocab.insert(k.clone());
    }
    let vocab: Vec<String> = vocab.into_iter().collect();

    // Laplace-smoothed distributions; see smoothed_distribution() for
    // the rationale (partial-overlap vocabulary, KL ≥ 0 guarantee).
    let p = smoothed_distribution(&vocab, &before, bc);
    let q = smoothed_distribution(&vocab, &after, ac);

    Ok(DriftOutput {
        drift: drift(&p, &q),
        before_count: bc,
        after_count: ac,
    })
}
