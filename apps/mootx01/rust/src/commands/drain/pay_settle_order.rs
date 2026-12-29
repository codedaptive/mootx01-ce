//! commands/drain/pay_settle_order.rs — `pay_settle_order`, drain's duty reclaim and its settle pass over `DRAIN_SETTLE_ORDER`.

use std::fmt::Display;
use std::path::Path;

use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::EstateHandle;

use super::drain_settle_order::DRAIN_SETTLE_ORDER;
use crate::commands::closed_estate_line::closed_estate_line;
use crate::commands::drain_fact_settle_line::drain_fact_settle_line;

enum Pass {
    Paid,
    Closed,
    Poisoned,
}

/// Reclaims orphaned duty jobs, then pays each duty in `DRAIN_SETTLE_ORDER`; `true` when the estate closed under it.
pub(super) fn pay_settle_order(reg: &EstateRegistry, handle: &EstateHandle, fact_settings_directory: Option<&Path>) -> bool {
    let mut poisoned = match reclaim(reg, handle) {
        Pass::Closed => return true,
        Pass::Poisoned => true,
        Pass::Paid => false,
    };
    for kind in DRAIN_SETTLE_ORDER {
        let pass = match kind {
            DutyKind::FactExtraction => pay_fact_extraction(reg, handle, fact_settings_directory),
            _ if poisoned => continue,
            _ => pay_kind(reg, handle, kind),
        };
        match pass {
            Pass::Closed => return true,
            Pass::Poisoned => poisoned = true,
            Pass::Paid => {}
        }
    }
    false
}

fn reclaim(reg: &EstateRegistry, handle: &EstateHandle) -> Pass {
    let coord = match reg.coord.lock() {
        Ok(coord) => coord,
        Err(error) => return lock_poisoned(error),
    };
    match coord.reclaim_stale_duty_jobs(handle) {
        Ok(n) if n > 0 => eprintln!("mootx01 drain: reclaimed {n} orphaned duty job(s)"),
        Ok(_) => {}
        Err(error) => match closed_estate_line("drain", "duty reclaim", &error) {
            Some(line) => {
                eprintln!("{line}");
                return Pass::Closed;
            }
            None => eprintln!("mootx01 drain warning: duty reclaim failed: {error} — continuing"),
        },
    }
    Pass::Paid
}

fn pay_kind(reg: &EstateRegistry, handle: &EstateHandle, kind: DutyKind) -> Pass {
    let mut coord = match reg.coord.lock() {
        Ok(coord) => coord,
        Err(error) => return lock_poisoned(error),
    };
    let pass_now_ms = substrate_types::epoch_millis::epoch_millis_from_secs(aria_mcp::dream_runner::wall_now_epoch_secs());
    let outcome = coord.pay_duty_until_settled_with(handle, kind, pass_now_ms, |report| {
        eprintln!("mootx01 drain: {} — {} paid, {} remaining", kind.wire_name(), report.units_paid, report.remaining_debt);
    });
    if let Err(error) = outcome {
        if let Some(line) = closed_estate_line("drain", &format!("{} settle", kind.wire_name()), &error) {
            eprintln!("{line}");
            return Pass::Closed;
        }
        eprintln!("mootx01 drain warning: {} settle error: {error} — continuing", kind.wire_name());
    }
    Pass::Paid
}

fn pay_fact_extraction(reg: &EstateRegistry, handle: &EstateHandle, fact_settings_directory: Option<&Path>) -> Pass {
    let Some(cycle) = aria_mcp::runtime::build_fact_extraction_settle_cycle(&reg.coord, *handle, fact_settings_directory) else {
        return Pass::Paid;
    };
    let (line, closed) = drain_fact_settle_line(cycle());
    eprintln!("{line}");
    if closed { Pass::Closed } else { Pass::Paid }
}

fn lock_poisoned(error: impl Display) -> Pass {
    eprintln!("mootx01 drain warning: duties skipped — coordinator lock poisoned: {error}");
    Pass::Poisoned
}
