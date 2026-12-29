use crate::estate_host::EstateHostStopReport;

/// One stderr clause describing what a host's stop did.
pub(super) fn describe_stop(report: &EstateHostStopReport) -> String {
    match &report.close_error {
        Some(error) => format!(
            "host stopped ({} workers joined); closing the estate failed: {error}",
            report.workers_joined
        ),
        None => format!(
            "host stopped ({} workers joined, estate {})",
            report.workers_joined,
            if report.closed { "closed" } else { "left open" }
        ),
    }
}
