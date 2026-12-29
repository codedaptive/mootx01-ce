// sensitivity_inheritance_tests.rs
//
// LocusKit store-layer acceptance tests for sensitivity inheritance (§D.1–D.2).
//
// These tests drive the two store-layer primitives directly
// (`consolidate_transactionally`, `fold_in_transactionally`) and the Estate
// verb surface (`propose`) to verify that each produces correctly-stamped
// adjective_bitmap values in bits 6–11 per cookbook §2.3.
//
// ## What is tested
//
// - `consolidate_transactionally`: each `_consolidated_from` tunnel is stamped
//   with max(vague, constituent) adjective sensitivity.
// - `fold_in_transactionally`: the supersedes tunnel carries max(v2, prior vague
//   item) sensitivity;
//   each `_consolidated_from` tunnel carries max(v2, constituent).
// - `Estate::propose`: the returned proposal's adjective sensitivity (bits
//   6–11) mirrors the target drawer's sensitivity tier.
//
// ## Scope
//
// These tests exercise the LocusKit store and Estate verb layers only — they
// do NOT invoke the GeniusLocusKit coordinator or the consolidation cycle.
// The GLK-layer acceptance tests (including the vague-recall ceiling and
// full-cycle max-sensitivity correctness) live in
// `GeniusLocusKit/rust/tests/sensitivity_inheritance_consolidation_tests.rs`.
//
// The tests live under `sensitivity_inheritance_tests/`; the shared drawer builders are in
// `support.rs`.

mod support;
mod consolidate_tunnel_stamps;
mod fold_in_tunnel_stamps;
mod propose_inheritance;
mod vault_class_floor;
