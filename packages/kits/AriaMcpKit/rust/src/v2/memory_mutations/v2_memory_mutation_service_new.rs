//! The constructor of `V2MemoryMutationService`.

use super::V2MemoryMutationService;

impl<A, L> V2MemoryMutationService<A, L> { pub fn new(authority: A, lower: L) -> Self { Self { authority, lower } } }
