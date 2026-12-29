// node_motion.rs
//
// The node-layer motion model.
// Pure fold. Diffusion is the time-axis peer of
// distillation; this is the BOTTOM layer (the node), folding one node's audit
// history {verb, hlc, anchor} into volatility + topic trajectory + reanchor.
//
// The decay weight exp(-λ·Δt_days) is the per-layer noise schedule: the node
// layer is HIGH frequency, so λ is LARGE (an open ablation parameter).
// `fold` is pure and deterministic; the live convenience over the estate audit
// log is storage glue held outside this module.
//
// Conformance: the structural outputs (trajectory, event_count, reanchored,
// last_event_physical_ms) are exact; volatility is an exp()/f64
// computation, reproducible-within-config (arch spec §6), asserted to tolerance.

mod fold;
mod default_node_lambda;
mod node_motion_impl;

use genius_locus_kit::audit::log::EntryUUID;

pub use fold::fold;
pub use default_node_lambda::DEFAULT_NODE_LAMBDA;

#[cfg(test)]
use genius_locus_kit::audit::log::{UnifiedAuditEntry, UnifiedAuditValue};

/// The node-layer motion model for a single row.
#[derive(Debug, Clone, PartialEq)]
pub struct NodeMotion {
    pub row_id: EntryUUID,
    pub volatility: f64,
    pub event_count: usize,
    pub last_event_physical_ms: Option<i64>,
    pub anchor_trajectory: Vec<u64>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use genius_locus_kit::audit::log::{AuditTier, UnifiedAuditVerb};
    use substrate_types::hlc::HLC;
    use substrate_types::lattice_anchor::LatticeAnchor;

    const ROW: EntryUUID = EntryUUID([7u8; 16]);
    const DAY: i64 = 86_400_000;

    fn anchor_code(s: &str) -> u64 {
        LatticeAnchor::udc(s).udc_code
    }

    fn entry(ms: i64, field: &str, after: UnifiedAuditValue) -> UnifiedAuditEntry {
        UnifiedAuditEntry::new(
            AuditTier::Locus,
            HLC { physical_time: ms, logical_count: 0, node_id: 1 },
            UnifiedAuditVerb::Mutate,
            ROW,
            field.to_string(),
            UnifiedAuditValue::Null,
            after,
            None,
        )
    }

    #[test]
    fn folds_history() {
        let entries = vec![
            entry(8 * DAY, "operational", UnifiedAuditValue::Bitmap(1)),
            entry(8 * DAY, "latticeAnchor", UnifiedAuditValue::Integer(anchor_code("530") as i64)),
            entry(9 * DAY, "latticeAnchor", UnifiedAuditValue::Integer(anchor_code("004") as i64)),
            entry(10 * DAY, "adjective", UnifiedAuditValue::Bitmap(2)),
        ];
        let m = fold(&entries, ROW, 10 * DAY, 0.5);
        assert_eq!(m.event_count, 3);
        assert_eq!(m.anchor_trajectory, vec![anchor_code("530"), anchor_code("004")]);
        assert_eq!(m.current_anchor(), Some(anchor_code("004")));
        assert!(m.reanchored());
        assert_eq!(m.last_event_physical_ms, Some(10 * DAY));
        let expected = 1.0 + (-0.5f64).exp() + (-1.0f64).exp();
        assert!((m.volatility - expected).abs() < 1e-9);
    }

    #[test]
    fn empty_history() {
        let m = fold(&[], ROW, 0, 0.5);
        assert_eq!(m.event_count, 0);
        assert_eq!(m.volatility, 0.0);
        assert!(m.anchor_trajectory.is_empty());
        assert_eq!(m.current_anchor(), None);
        assert!(!m.reanchored());
    }

    // Two mutations in the SAME physical millisecond are distinct HLCs
    // (logical_count differs) and must each count as a mutation moment. Field
    // entries sharing ONE full HLC (one write, many fields) must still collapse to
    // a single event.
    #[test]
    fn same_millisecond_distinct_hlcs_are_distinct_events() {
        let entry_lc = |ms: i64, lc: i32, field: &str| {
            UnifiedAuditEntry::new(
                AuditTier::Locus,
                HLC { physical_time: ms, logical_count: lc, node_id: 1 },
                UnifiedAuditVerb::Mutate,
                ROW,
                field.to_string(),
                UnifiedAuditValue::Null,
                UnifiedAuditValue::Bitmap(1),
                None,
            )
        };
        let entries = vec![
            // Write A: two field entries sharing one HLC → ONE event.
            entry_lc(8 * DAY, 0, "operational"),
            entry_lc(8 * DAY, 0, "adjective"),
            // Write B: same millisecond, logical_count bumped → a SECOND event.
            entry_lc(8 * DAY, 1, "operational"),
        ];
        let m = fold(&entries, ROW, 8 * DAY, 0.5);
        assert_eq!(
            m.event_count, 2,
            "same-ms writes with distinct logical_count must count separately; \
             intra-write field entries sharing one HLC must still collapse"
        );
        // Both events are zero-age → volatility = 2.0 exactly.
        assert!((m.volatility - 2.0).abs() < 1e-9);
    }

    #[test]
    fn stable_topic_not_reanchored() {
        let entries = vec![
            entry(3 * DAY, "latticeAnchor", UnifiedAuditValue::Integer(anchor_code("612") as i64)),
            entry(4 * DAY, "operational", UnifiedAuditValue::Bitmap(8)),
        ];
        let m = fold(&entries, ROW, 5 * DAY, 0.5);
        assert_eq!(m.event_count, 2);
        assert!(!m.reanchored());
        assert_eq!(m.current_anchor(), Some(anchor_code("612")));
    }
}
