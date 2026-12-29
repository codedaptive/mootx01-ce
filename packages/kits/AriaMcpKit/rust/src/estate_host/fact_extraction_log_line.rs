use genius_locus_kit::brain::duty_census::DutyDebtStatus;
use genius_locus_kit::brain::duty_queue::DutyKind;

use super::duty_debt_suffix::duty_debt_suffix;
use super::duty_failure_line::duty_failure_line;
use super::duty_line_due::duty_line_due;
use super::duty_log_line::duty_log_line;

pub(crate) fn fact_extraction_log_line(
    settled: i64,
    enabled: bool,
    last_remaining: &mut Option<usize>,
    secret: Option<&str>,
    read_debt: impl FnOnce() -> Result<DutyDebtStatus, String>,
) -> Option<String> {
    if !enabled {
        return None;
    }
    let status = match read_debt() {
        Ok(status) => status,
        Err(e) => return Some(duty_failure_line(DutyKind::FactExtraction, &e, secret)),
    };
    let line = duty_line_due(*last_remaining, settled > 0, status.owed).then(|| {
        format!(
            "{}{}",
            duty_log_line(DutyKind::FactExtraction, usize::try_from(settled).unwrap_or(0), 0, 0, status.owed),
            duty_debt_suffix(&status)
        )
    });
    *last_remaining = Some(status.owed);
    line
}
