// FormalConcepts recipe tests, one file per subject under `tests/`. The shared
// estate fixtures live in `../support.rs`.

// CK-FA-1, 2, 4, 5: mining over an estate: concept counts, extents, order, determinism.
mod mining;
// CK-FA-3, 7, 9: the attribute vocabulary each drawer contributes to the context.
mod attribute_vocabulary;
// CK-FA-6, 8: the discovery spine (trust, lattice anchors) and clearance scoping.
mod discovery_spine;
