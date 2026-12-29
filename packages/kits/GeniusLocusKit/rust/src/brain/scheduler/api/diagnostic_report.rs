// brain/scheduler/api/diagnostic_report.rs — the diagnostic emission payload.

/// Diagnostic emission. Architecture spec §11.1 specifies this class
/// is "not a verb call; surfaced via `signal_status()`."
#[derive(Debug, Clone, PartialEq)]
pub struct DiagnosticReport {
    pub title: String,
    pub detail: String,
    /// Observed-at as nanoseconds since the Unix epoch. Integer nanoseconds
    /// keep conformance vectors exactly comparable.
    pub observed_at_nanos: i64,
}
