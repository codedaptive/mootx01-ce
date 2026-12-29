use super::V2DreamService;

impl<A, L> V2DreamService<A, L> {
    pub fn new(authority: A, lower: L) -> Self { Self { authority, lower } }
}
