// brain/duty_census/estate_coordinator_census_lane.rs — the drain-status form
// of the census's latest answer.

use crate::brain::duty_queue::DutyKind;
use crate::coordinator::EstateCoordinator;
use crate::EstateHandle;

impl EstateCoordinator {
    /// The drain-status form of the census's latest answer for `kind`: the
    /// pending count it reported and `detail` followed by its age in whole
    /// seconds (`, census 12s ago`), or 0 and `, census pending` when the
    /// duty queue has not counted `kind` on this open yet. Reads only the
    /// coordinator's memory; never counts. A reading stamped after
    /// `now_millis` reads 0s.
    pub(crate) fn duty_census_lane(&self, handle: &EstateHandle, kind: DutyKind, detail: &str, now_millis: i64) -> (usize, String) {
        let reading = self.duty_census.borrow().get(handle).and_then(|census| census.readings.get(&kind).copied());
        match reading {
            None => (0, format!("{detail}, census pending")),
            Some(reading) => {
                // Whole seconds, floored, clamped at 0 for a reading from a
                // caller's future clock (a test's fixed `now`).
                let seconds = (now_millis - reading.at_millis).max(0) / 1000;
                (reading.count, format!("{detail}, census {seconds}s ago"))
            }
        }
    }

    pub(crate) fn duty_census_held(&self, handle: &EstateHandle, kind: DutyKind) -> usize {
        if kind == DutyKind::FactsBackfill {
            return self.facts_backfill_debt(handle);
        }
        self.duty_census.borrow().get(handle).and_then(|census| census.counts.get(&kind).copied()
            .or_else(|| census.readings.get(&kind).map(|reading| reading.count))).unwrap_or(0)
    }
}
