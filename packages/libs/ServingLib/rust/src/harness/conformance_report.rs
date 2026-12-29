use super::CaseDifference;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConformanceReport {
    pub cases_run: usize,
    pub differing: Vec<CaseDifference>,
}
