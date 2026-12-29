// format_exclusions.rs: writes the v2 reason for a list of clauses.

use super::{ExclusionClause, EXCLUSIONS_V2};

/// The v2 reason for `clauses` (callers pass at least one).
pub(crate) fn format_exclusions(clauses: &[ExclusionClause]) -> String {
    let written: Vec<String> = clauses.iter().map(|clause| {
        let scope = clause.scope.as_ref().map(|ranges| format!("@{}",
            ranges.iter().map(|r| format!("{}:{}", r.start, r.end)).collect::<Vec<_>>().join(","))).unwrap_or_default();
        format!("{}{}={}", clause.digest, scope, clause.shapes.join(","))
    }).collect();
    format!("{EXCLUSIONS_V2}{}", written.join(";"))
}
