//! `ExternalModelResourceEstimate`.

/// A conservative estimate for one loaded native model instance. The manager
/// callback maps this to an external allocation with unknown measured RSS.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternalModelResourceEstimate {
    pub id: String,
    pub owner_id: String,
    pub estimated_peak_bytes: i64,
}
