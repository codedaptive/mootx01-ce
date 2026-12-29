use super::AdapterAssignmentCause;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplateAdapterPick {
    Base,
    Measured,
    Assigned(AdapterAssignmentCause),
}
