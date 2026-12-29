use super::{V2DreamCycleReceipt, V2DreamedTunnelPair};

/// The completed receipt: the cycle's own counts and pairs from `report`, the
/// contradiction hunt's counts, and the optional sweep counts as `run` found them.
pub(super) fn receipt_from_report(
    report: neuron_kit::DreamingCycleReport,
    contradictions_proposed: u64,
    contradiction_candidates_borderline: u64,
    subjects_backfilled: Option<u64>,
    associations_written: Option<u64>,
    associations_non_unique_probes: Option<u64>,
) -> V2DreamCycleReceipt {
    V2DreamCycleReceipt {
        candidates_considered: report.candidates_considered as u64,
        proposals_emitted: report.proposals_emitted.into_iter().map(|value| value.target).collect(),
        dreamed_tunnel_pairs: report.dreamed_tunnel_pairs.into_iter().map(V2DreamedTunnelPair::from).collect(),
        suppressed_duplicates: report.suppressed_duplicates as u64,
        below_threshold: report.below_threshold as u64,
        contradictions_proposed,
        contradiction_candidates_borderline,
        subjects_backfilled,
        associations_written,
        associations_non_unique_probes,
    }
}
