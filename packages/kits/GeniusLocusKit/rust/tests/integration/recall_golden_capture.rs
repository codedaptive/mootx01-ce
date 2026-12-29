// recall_golden_capture.rs — the recorded outputs of Rust recall over the
// recall fixtures the GLK Rust tests build, asserted byte for byte against
// `tests/golden/recall_outputs.json`.
//
// The golden holds this port's recall outputs with the body-free pool load,
// bodies from late reads, and the graph lane ranking only the tunnel
// neighbours the frame admits (GENIUSLOCUSKIT_SPEC § Plan, fetch; the three
// four-drawer content-predicate UnionBest outputs carry the graph-lane rule).
// A change to the pool load, the tie-break, the MMR view or the returned rows
// that moves any hit, order, score column or body fails it.
//
// Every fixture is the builder the owning test file uses (made `pub(crate)`
// there), plus the graph-lane estate `recall_graph_lane_tests` builds inline,
// copied here as `graph_lane_estate`. Each fixture runs a fixed request
// matrix: Hybrid and CorpusOnly under MatrixAware and Raw, UnionBest under
// all four scorings, each at Structured, Full and BitmapOnly, with the
// fixture's question and without one; plus a content-predicate frame (the
// question's first word) for Hybrid and UnionBest MatrixAware at every
// level. The two budget-stage estates run only their own UnionBest
// MatrixAware sub-span request at the three levels. The sub-span estate uses
// four short bodies and a two-window budget; the MMR estate has a wide pool
// of long bodies. Each call runs 100,000 time units after the last, past the
// fetch cache's window, so every call reads cold.
//
// Every fixture is built with LocusKit's sequential drawer-id seam
// (`drawer_id_mint::set_sequential_drawer_ids`, test-seams only), so a tie
// that falls to the id comparison orders the same way on every run. A hit is
// still recorded by its label rather than its id:
// `d<n>`, the index of its (event time, body) in the estate's rows sorted on
// that pair. A body up to 96 bytes is recorded verbatim, a longer one as its
// length and FNV-1a 64 digest. Every score column is recorded as its f32 bit
// pattern (NaN equals NaN; one ulp differs).
//
// Regenerate (only when a change is meant to move recall output): run the
//   integration group (`make test-one DIR=packages/kits/GeniusLocusKit/rust GROUP=integration`)
//   with RECALL_GOLDEN_WRITE=1 set; without it the test only compares.

mod cases;
mod golden;
mod records;
mod support;
