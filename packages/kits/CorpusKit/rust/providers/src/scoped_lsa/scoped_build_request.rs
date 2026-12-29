//! `ScopedBuildRequest`.

#[derive(Clone, Debug)]
pub struct ScopedBuildRequest {
    pub wing_id: String,
    pub membership_revision: String,
    pub max_documents: usize,
    pub now_millis: i64,
}
