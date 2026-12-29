use std::collections::{BTreeMap, BTreeSet};

use locus_kit::drawer::Drawer;
use uuid::Uuid;

use super::record_read_under_grant::record_read_under_grant;
use crate::estate_registry::OpenEstate;
use crate::v2::core_memory::V2MemoryOperationContext;
use crate::v2::read_under_grant_audit::ReadGate;

/// Under a live grant, a row that would be returned to the caller
/// (unambiguous, requested, provenance-visible) whose OWN adjective
/// sensitivity is restricted/secret is served only after its
/// sensitivity_read_under_grant row is written, in request order (the first
/// occurrence of each id). A row whose write fails is removed from `selected`
/// as if the ceiling had gated it, so a request left with nothing takes the
/// not-found path. `gate` is the get's one read gate, which the far endpoints
/// of its tunnels pass through after. The v2 get path serves all three depths
/// (subject, distilled, full) through one shared record path, so this one
/// audit site covers them.
pub(super) fn admit_selected_drawers(
    estate: &OpenEstate,
    context: &V2MemoryOperationContext,
    gate: &mut ReadGate,
    requested_order: &[Uuid],
    ambiguous: &BTreeSet<Uuid>,
    selected: &mut BTreeMap<Uuid, &Drawer>,
) {
    let drawers: Vec<Drawer> = requested_order.iter()
        .filter(|memory_id| !ambiguous.contains(memory_id))
        .filter_map(|memory_id| selected.get(memory_id))
        .map(|drawer| (*drawer).clone())
        .collect();
    gate.admit_drawers(drawers, |candidate| record_read_under_grant(estate, context, candidate));
    selected.retain(|_, drawer| !gate.failed(&drawer.id));
}
