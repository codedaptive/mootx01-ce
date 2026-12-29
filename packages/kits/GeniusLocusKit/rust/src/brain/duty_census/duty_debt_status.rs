// brain/duty_census/duty_debt_status.rs — a duty's debt with what can be paid
// now kept apart from what is owed.

/// A duty's debt: owed, payable now, and why nothing is payable while its lane is off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DutyDebtStatus {
    pub owed: usize,
    pub payable: usize,
    pub stop_reason: Option<String>,
}
