//! A recall-lens service: one authority and one lower adapter.
pub struct V2RecallLensService<A, L> {
    pub(super) authority: A,
    pub(super) lower: L,
}
