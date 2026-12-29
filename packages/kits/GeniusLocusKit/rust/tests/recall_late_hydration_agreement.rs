// recall_late_hydration_agreement.rs — the recall outcomes both ports share
// under GENIUSLOCUSKIT_SPEC. Twin of
// Swift `RecallLateHydrationAgreementTests.swift`, case for case, with the
// same fixtures, the same requests and the same expected labels (`d<i>` = the
// i-th captured drawer). Every fixture is built with LocusKit's sequential
// drawer ids (`drawer_id_mint::set_sequential_drawer_ids`, test-seams only),
// as the Swift twin's are (`DrawerIDMint.withSequentialDrawerIDs`), so a tie
// that falls to the id orders the same way in both ports.
//
//   (a) graph-lane estate, UnionBest MatrixAware Structured question: both
//       rows return their bodies (the returned-rows body read).
//   (b) span ledger estate, CorpusOnly and Hybrid Raw question at Structured
//       and BitmapOnly: BM25 ties ordered by the rows' bodies, no body returned.
//   (c) anti-similar estate, UnionBest MatrixAware question at BitmapOnly and
//       Full: the pool holds every lane's proposals before the caps and the
//       tie window applies to it.
//   (d) a failed union-best pool load keeps the pool's rows without a drawer.
//   (e) Hybrid's index is the whole locus scan: a hit beyond the ranked head
//       keeps its drawer even when the extra-id load fails.
//   (f) a failed CorpusOnly load keeps the candidates without a drawer.
//   (g) the Hybrid and CorpusOnly Hamming lane reads `frontierK` deep.
//   (h) Hybrid fuses before the frame drop; CorpusOnly filters its lane
//       lists first.

mod bm25_ties;
mod failed_loads;
mod frame_drop;
mod hamming_depth;
mod support;
mod union_best;
