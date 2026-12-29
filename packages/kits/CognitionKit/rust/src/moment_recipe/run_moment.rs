use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use substrate_ml::moment_summary::{MomentSummary, RowLite};
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLC;

use crate::error::{RecipeRunError, SubstrateError};

use neuron_kit::moment_signature;

use super::MomentOutput;

/// Read the primary window's fingerprints through the GLK surface, OR-reduce
/// each comparison window to a single candidate, and surface the
/// MomentSignature lens.
///
/// An empty primary window or empty candidate list yields a zero signature and
/// empty ranking (B-8 total-over-edge-input posture).
///
/// - `coord`: open GeniusLocusKit coordinator.
/// - `handle`: open estate handle.
/// - `window`: primary window as `(start_epoch, end_epoch)` (closed, epoch
///   milliseconds); the OR-reduced signature characterises this moment.
/// - `comparison_windows`: windows to rank against the primary signature.
///   Windows with no fingerprints contribute no candidate (counted, skipped).
/// - `now`: current clock tick passed in for determinism (I-6). Not used in the
///   computation; accepted to satisfy the read-only lens-recipe contract (B-6).
pub fn run_moment(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    window: (i64, i64),
    comparison_windows: &[(i64, i64)],
    now: i64,
) -> Result<MomentOutput, RecipeRunError> {
    // `now` is unused: the fingerprint reads are window-scoped.
    let _ = now;

    let window_fingerprints = coord
        .glk_fingerprints_captured(handle, window.0, window.1)
        .map_err(|e| SubstrateError::new("glk_fingerprints_captured", format!("{e:?}")))?;
    let window_count = window_fingerprints.len();

    // Wrap as RowLite. `moment_signature` reads only `.fingerprint`, so
    // `capture_hlc` is HLC::ZERO, a placeholder: the GLK read returns no HLC.
    let primary_rows: Vec<RowLite> = window_fingerprints
        .iter()
        .map(|&fp| RowLite { fingerprint: fp, capture_hlc: HLC::ZERO })
        .collect();

    // OR-reduce each comparison window to a single candidate fingerprint.
    // Windows with no fingerprints are skipped so the candidate list stays
    // compact and indices do not corrupt the ranking.
    let mut comparison_counts: Vec<usize> = Vec::with_capacity(comparison_windows.len());
    let mut candidates: Vec<Fingerprint256> = Vec::with_capacity(comparison_windows.len());
    for &(start, end) in comparison_windows {
        let fps = coord
            .glk_fingerprints_captured(handle, start, end)
            .map_err(|e| SubstrateError::new("glk_fingerprints_captured", format!("{e:?}")))?;
        comparison_counts.push(fps.len());
        if !fps.is_empty() {
            candidates.push(MomentSummary::or_reduce(&fps));
        }
    }

    let result = moment_signature(&primary_rows, &candidates);

    Ok(MomentOutput { result, window_count, comparison_counts })
}
