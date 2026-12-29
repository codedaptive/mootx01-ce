/// The detail of the `StorageError::ConstraintViolation` a write is refused
/// with when the estate clock cannot draw another stamp for the inbound seam,
/// an upgrade pass or a store write that refuses as storage (ruling R-295). The stamp is drawn inside the write's transaction, which
/// rolls back, so nothing is written. Built only by [`clock_refusal`](super::clock_refusal).
pub const CLOCK_EXHAUSTED_REFUSAL: &str =
    "R-295: the HLC counter is exhausted: the write is refused with nothing written";
