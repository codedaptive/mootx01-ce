use super::NonResidentReason;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeywordIndexResidency {
    Resident,
    NonResident(NonResidentReason),
}
