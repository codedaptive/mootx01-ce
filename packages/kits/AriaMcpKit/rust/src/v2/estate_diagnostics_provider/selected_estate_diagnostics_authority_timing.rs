use crate::v2::estate_diagnostics::{EstateDiagnosticsFailure, EstateTiming};
use uuid::Uuid;

use super::SelectedEstateDiagnosticsAuthority;

/// Upper bound on the audit events one timing report retains, counted over the
/// whole report: pages accumulate into one buffer, and the cap bounds that
/// buffer and the derivation run over it, not just a single page read. Each
/// request starts a fresh scan with no cursor and pages by the last HLC seen.
/// Reaching the cap sets `truncated` without probing for another event, so a
/// report whose audit holds exactly this many events is also marked truncated.
/// Nothing resumes the scan on the next request: the watermark is derived from
/// the retained events only, so a truncated report covers a bounded window of
/// the audit, not its full history.
///
/// Why a ceiling at all: the derivation pairs captures with later markers, so
/// it needs every retained event in memory at once (it cannot run page by
/// page). Without a cap, one timing report would hold the entire audit log.
/// The cap trades report reach against that memory and derivation cost: a
/// smaller value truncates more reports, a larger one lets a single call hold
/// more.
///
/// Why this value: it is 64 full pages of `TIMING_PAGE_SIZE` (64 * 4096). It
/// was chosen when the cap was introduced, as a margin over the largest audit
/// log then observed on a live estate. That measurement is recorded in the git
/// history of the timing report's cap, not in the source, and nothing here
/// shows it has been repeated, so the value is not known to still sit at that
/// margin.
const TIMING_WINDOW_MAX_EVENTS: usize = 262_144;
/// Audit events read per page. It bounds how many events one `audit_events`
/// read materializes at a time; the report still accumulates every page into
/// one buffer, so this does not bound the buffer, only each read. The cap
/// above is a whole number of these pages. The source records no measurement
/// behind 4096 itself, and the choice between it and another size is not
/// documented.
const TIMING_PAGE_SIZE: usize = 4096;

impl<'a> SelectedEstateDiagnosticsAuthority<'a> {
    pub(super) fn timing(
        coord: &genius_locus_kit::EstateCoordinator,
        handle: &genius_locus_kit::EstateHandle,
    ) -> Result<EstateTiming, EstateDiagnosticsFailure> {
        let mut events = Vec::new();
        let mut cursor = None;
        let mut truncated = false;
        while events.len() < TIMING_WINDOW_MAX_EVENTS {
            let page = coord
                .audit_events(handle, cursor, TIMING_PAGE_SIZE)
                .map_err(|error| Self::map_error("timing report", error))?;
            let remaining = TIMING_WINDOW_MAX_EVENTS - events.len();
            let page_len = page.len();
            let last_hlc = page.last().map(|event| event.hlc);
            events.extend(page.into_iter().take(remaining).map(|event| {
                neuron_kit::timing_derivation::TimingAuditEvent {
                    verb: event.verb,
                    physical_time_ms: event.hlc.physical_time,
                    row_id: Uuid::from_u128(event.row_id.0).to_string(),
                    reason: event.reason,
                }
            }));
            if page_len > remaining || events.len() == TIMING_WINDOW_MAX_EVENTS {
                truncated = true;
                break;
            }
            if page_len != TIMING_PAGE_SIZE { break; }
            cursor = last_hlc;
        }
        let timing = neuron_kit::timing_derivation::derive_timings(&events, 0);
        Ok(EstateTiming { watermark_ms: timing.watermark_ms, truncated })
    }
}
