//! The active-tunnel bitmap predicate.
use super::*;

/// The active-tunnel bitmap predicate as a store term: lifecycle bits 3–5
/// zero (`TunnelLifecycle::Active`) and the retirement bit 13 clear.
pub(super) fn active_tunnel_predicate() -> StoragePredicate {
    StoragePredicate::BitwiseEq {
        column: Column::new(T_TUNNELS, "operationalBitmap"),
        expected: 0,
        mask: 0x38 | Tunnel::IS_RETIRED_BIT,
    }
}
