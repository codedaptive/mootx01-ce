//! `ScopedLsaDocument`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopedLsaDocument {
    pub id: String,
    pub revision: i64,
    pub digest: String,
    pub text: String,
}
