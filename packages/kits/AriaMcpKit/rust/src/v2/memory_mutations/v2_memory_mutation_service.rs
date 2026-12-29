//! `V2MemoryMutationService`: the typed memory mutation service over an
//! authority and a lower.

pub struct V2MemoryMutationService<A, L> { pub(super) authority: A, pub(super) lower: L }
