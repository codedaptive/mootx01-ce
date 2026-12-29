use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_fingerprint::EstateFingerprintFamilies;
use locus_kit::filter::RecallFrame;
use neuron_kit::{dp_summary, summary_overlap};
use substrate_types::fingerprint256::Fingerprint256;

use crate::error::{RecipeRunError, SubstrateError};

use super::{shared_key, MindOverlap};

/// Default differential-privacy budget for the aggregate. epsilon high enough
/// that the aggregate is informative on modest estates; delta/k per the DP
/// reduction's contract.
const EPSILON: f64 = 8.0;
const DELTA: f64 = 1e-6;
// k-anonymity > 1 so only bits SHARED by several memories survive the
// reduction — the summary becomes the estate's dominant structure, not a
// near-all-ones saturation (k=1 keeps any bit any single drawer sets, which
// saturates and makes every estate look identical).
const K_ANONYMITY: usize = 3;

/// Compute the privacy-preserving overlap between estate `handle_a` and estate
/// `handle_b`. Reads each estate independently, reduces each to a DP summary
/// under a shared family + seed, and compares only the summaries. Either estate
/// empty ⇒ overlap 0. Read-only; recall failure → `RecipeRunError::Substrate`.
pub fn run_mind_overlap<F>(
    coord: &EstateCoordinator,
    handle_a: &EstateHandle,
    handle_b: &EstateHandle,
    make_frame: F,
    now: i64,
) -> Result<MindOverlap, RecipeRunError>
where
    F: Fn() -> RecallFrame,
{
    // Shared family key + DP seed from both estate UUIDs (symmetric), so both
    // sides fingerprint into the same space and add comparable DP noise.
    let uuid_a = coord
        .estate_for(handle_a)
        .map_err(|e| SubstrateError::new("estate", format!("{e:?}")))?
        .estate_uuid();
    let uuid_b = coord
        .estate_for(handle_b)
        .map_err(|e| SubstrateError::new("estate", format!("{e:?}")))?
        .estate_uuid();
    let shared_key = shared_key(&uuid_a, &uuid_b);
    let seed = substrate_types::fnv::hash64(&shared_key);
    let families = EstateFingerprintFamilies::new(shared_key);

    let summarize = |handle: &EstateHandle| -> Result<(Fingerprint256, usize), RecipeRunError> {
        let drawers = coord
            .recall(handle, make_frame(), now)
            .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;
        let fps: Vec<Fingerprint256> = drawers.iter().map(|d| families.fingerprint(d)).collect();
        let summary = dp_summary(&fps, EPSILON, DELTA, K_ANONYMITY, seed);
        Ok((summary, drawers.len()))
    };

    let (summary_a, ac) = summarize(handle_a)?;
    let (summary_b, bc) = summarize(handle_b)?;

    // Only whether each side cleared the k-anonymity floor is returned, never the
    // raw counts: exact counts would undo the DP noising on the summary.
    let a_sufficient = ac >= K_ANONYMITY;
    let b_sufficient = bc >= K_ANONYMITY;

    // Below k-anonymity, no fingerprint bit can reach the DP-OR threshold, so
    // both summaries collapse to identical all-zero/noise-only aggregates and
    // summary_overlap returns a false 1.0 for unrelated tiny estates. Treat < k
    // recalled drawers as insufficient data => 0 overlap (subsumes the
    // empty-estate case, since 0 < K_ANONYMITY).
    if !a_sufficient || !b_sufficient {
        return Ok(MindOverlap {
            overlap: 0.0,
            a_sufficient,
            b_sufficient,
        });
    }

    Ok(MindOverlap {
        overlap: summary_overlap(summary_a, summary_b),
        a_sufficient,
        b_sufficient,
    })
}
