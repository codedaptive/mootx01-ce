#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactDerivationSourceGuard {
    pub source_id: String,
    pub content: String,
    pub content_kind: i64,
    pub adjective_bitmap: i64,
    pub provenance: i64,
}
