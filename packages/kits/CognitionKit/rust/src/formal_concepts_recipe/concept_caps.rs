//! Concept caps mirrored from the Swift port. Neither is read: the Rust output
//! has no cover deltas and no implications.

/// Maximum number of mined concepts fed to the O(N²) cover-delta step.
/// Mirrors Swift `FormalConcepts.coverDeltaConceptCap`. Not read: the Rust
/// output has no cover deltas (C-7 gap K-8, SPEC § 10.1).
#[allow(dead_code)]
const COVER_DELTA_CONCEPT_CAP: usize = 100;

/// Maximum number of mined concepts fed to `concept_implications`. The
/// implication engine iterates over all supplied concepts, and the cap bounds
/// that enumeration. Mirrors Swift `FormalConcepts.implicationConceptCap`. Not
/// read: the Rust output has no implications (C-7 gap K-8, SPEC § 10.1).
#[allow(dead_code)]
const IMPLICATION_CONCEPT_CAP: usize = 100;
