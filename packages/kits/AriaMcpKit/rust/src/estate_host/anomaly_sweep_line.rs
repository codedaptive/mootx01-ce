use genius_locus_kit::brain::duty_queue::DutyKind;

use super::duty_line_due::duty_line_due;
use super::duty_log_line::duty_log_line;

pub(crate) fn anomaly_sweep_line(last_remaining: &mut Option<usize>, paid: usize, remaining: usize) -> Option<String> {
    let due = duty_line_due(*last_remaining, paid > 0, remaining);
    *last_remaining = Some(remaining);
    due.then(|| duty_log_line(DutyKind::AnomalySweep, paid, 0, 0, remaining))
}
