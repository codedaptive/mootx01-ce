use genius_locus_kit::brain::duty_census::DutyDebtStatus;

pub(crate) fn duty_debt_suffix(status: &DutyDebtStatus) -> String {
    if status.payable >= status.owed {
        return String::new();
    }
    match &status.stop_reason {
        Some(reason) => format!(", lane off: {reason}"),
        None => format!(", {} payable", status.payable),
    }
}
