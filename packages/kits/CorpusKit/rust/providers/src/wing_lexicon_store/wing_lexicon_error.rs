//! `WingLexiconError`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WingLexiconError { InvalidWingID, InvalidCohort, Dirty, Unavailable, ChangedCohort, WorkLimit, CorruptPayload, Storage(String) }
impl std::fmt::Display for WingLexiconError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for WingLexiconError {}
