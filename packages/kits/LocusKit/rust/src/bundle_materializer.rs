//! Bundle materializer.
//!
//! Recomputes the bundle-algebra count-vector aggregates from drawers.
//! It is the caller of `count_fold_256` and the consumer side of the
//! drawer-to-fingerprint derivation. It materializes Bundle A, the active
//! centroid, per room and rolls it up to the wing.
//!
//! Bundle A cannot be maintained incrementally — active membership
//! changes and the fold does not subtract — so it is recomputed:
//! gather the active drawers under a node, derive their fingerprints,
//! and fold them into a count-vector. The per-row fingerprints are
//! computed on demand here and discarded; only the aggregate is
//! stored. In the running system this recompute is a Dreaming tick
//! (temporal compression / cognition bundle export); the materializer
//! is the operation that tick invokes.
//!
//! ## Caller contract
//!
//! `materialize_room` takes the active drawer slice from the caller rather
//! than fetching it. The Rust `DrawerStore` trait provides `drawers_in_wing_room`
//! on every concrete store, so callers compose
//! `materialize_room(wing, room, &store.drawers_in_wing_room(wing, room)?, now)`.
//!
//! The kernel is `substrate_kernel::kernel::ScalarKernel`, the scalar reference
//! that every backend must match bit for bit. SIMD backends implement the same
//! `SubstrateKernel` trait, so a caller can substitute one by value.

mod bundle_materializer_methods;
mod bundle_materializer_struct;
#[cfg(test)]
mod tests;

pub use self::bundle_materializer_struct::BundleMaterializer;
