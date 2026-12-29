#[derive(Debug, PartialEq, Eq)]
pub enum FlatLayoutStepOutcome {
    Done,
    LayoutConflict,
    KeyConflict,
    OwnerError,
    Other(String),
}
