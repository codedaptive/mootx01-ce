//! commands/drain/drain_roots_still_owed.rs — `drain_roots_still_owed`, whether the estate still owes its Merkle root rebuild after drain's settle passes.

use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::{EstateCoordinator, EstateHandle};

use crate::commands::closed_estate_line::closed_estate_line;

/// Pays the root rebuild once more while `merkle_rollup_pending` reads "1", then answers whether it still does.
pub(super) fn drain_roots_still_owed(reg: &EstateRegistry, handle: &EstateHandle) -> bool {
    let Ok(mut coord) = reg.coord.lock() else {
        return true;
    };
    match rollup_pending(&coord, handle) {
        Some(false) => return false,
        None => return true,
        Some(true) => {}
    }
    let now_ms = substrate_types::epoch_millis::epoch_millis_from_secs(aria_mcp::dream_runner::wall_now_epoch_secs());
    if let Err(error) = coord.pay_duty_until_settled_with(handle, DutyKind::RootRebuild, now_ms, |r| {
        eprintln!("mootx01 drain: root-rebuild — {} paid, {} remaining", r.units_paid, r.remaining_debt);
    }) {
        eprintln!("mootx01 drain warning: root-rebuild settle error: {error} — continuing");
    }
    rollup_pending(&coord, handle).unwrap_or(true)
}

fn rollup_pending(coord: &EstateCoordinator, handle: &EstateHandle) -> Option<bool> {
    match coord.meta(handle, "merkle_rollup_pending") {
        Ok(value) => Some(value.as_deref() == Some("1")),
        Err(error) => closed_estate_line("drain", "root-rebuild check", &error).map(|_| false),
    }
}
