#[derive(Debug, PartialEq, Eq)]
pub enum VocabularyError {
    Overlap(String, String),
    BasisCollision(String),
    MalformedWidth(String),
    ValueExceedsWidth(String, i64),
}
