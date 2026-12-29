//! Building a recall-lens service from its authority and lower.
use super::V2RecallLensService;

impl<A, L> V2RecallLensService<A, L> {
    pub fn new(authority: A, lower: L) -> Self {
        Self { authority, lower }
    }
}
