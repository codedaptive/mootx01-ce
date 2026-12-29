use genius_locus_kit::brain::duty_queue::DutyDrainReport;
use genius_locus_kit::GeniusLocusKitError;

use super::basis_retrain_outcome::basis_retrain_outcome_line;
use super::closed_estate_line::closed_estate_line;

pub(crate) fn basis_retrain_pay_line(
    queued: Result<bool, GeniusLocusKitError>,
    pay: impl FnOnce() -> Result<DutyDrainReport, GeniusLocusKitError>,
) -> Option<String> {
    match queued.and_then(|_| pay()) {
        Ok(report) => basis_retrain_outcome_line(&report),
        Err(error) => Some(closed_estate_line("drain", "basis retrain", &error)
            .unwrap_or_else(|| format!("mootx01 drain warning: basis retrain error: {error} — continuing"))),
    }
}

#[cfg(test)]
#[path = "basis_retrain_pay_line_tests.rs"]
mod tests;
