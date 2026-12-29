#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanonicalFactRejection {
    EmptyValue,
    UnsupportedPredicate,
    InvalidCalendarValue,
}
