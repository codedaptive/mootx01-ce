// differential_report.rs — DifferentialReport, how a branch differs from its parent.

/// How a branch differs from its parent since derivation. `modified_in_branch`
/// is always empty (content-hash comparison is not implemented yet).
#[derive(Debug, Clone, PartialEq)]
pub struct DifferentialReport {
    pub new_in_branch: Vec<String>,
    pub modified_in_branch: Vec<String>,
    pub withdrawn_in_branch: Vec<String>,
}
