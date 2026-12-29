//! `looks_like_decision_line`: A line participates in the grammar only when it opens with one of the
//! three accepted form prefixes (case-sensitive by design — the controlled register is part of the
//! contract).

/// A line participates in the grammar only when it opens with one of
/// the three accepted form prefixes (case-sensitive by design — the
/// controlled register is part of the contract).
pub(super) fn looks_like_decision_line(line: &str) -> bool {
    line.starts_with("Decision:")
        || line.starts_with("Approved ")
        || line.starts_with("Replaces decision ")
}
