//! shadow_reclaim_guard_scoped_lsa_tests.rs
//!
//! Index of the tests for CorpusKit SPEC B-30 on the scoped LSA owners.
//! `ScopedLsaIndex::build_wing_lsa` owns `lsa-v1/<wing>`, and
//! `ScopedLsaIndex::reclaim_estate_lsa` owns `lsa-v1`.
//!
//! Twin vectors across ports with
//! ShadowReclaimGuardProviderTests (the ShadowReclaimGuardProviderTests*.swift files) for T4, T5, T8, T9 and T13-T19.
//!
//! Vectors (CORPUSKIT_SPEC B-30; CORPUSKIT_INTERFACE "Owned building shadows"):
//!
//!   T4  wing build resume. A completed build finds the orphan at G = S + 1 and
//!       a stale reference row under `<model>@G`. It publishes G, not G + 1, and
//!       the references under `<model>@G` are exactly the cohort.
//!   T5  wing build abandon. A build refused by the document budget ("work_budget")
//!       abandons the orphan. The serving generation stays at S.
//!   T8  estate reclaim. `reclaim_estate_lsa` ends the `lsa-v1` orphan and
//!       publishes its generation G. The reclaim keeps the `lsa-v1` registry row,
//!       so G is the serving generation both in the VectorStore that published it
//!       and in storage.
//!   T9  wing build error after resume. A build that resumes the orphan and then
//!       fails at its pre-publish recheck ends the orphan, and the serving
//!       generation stays at S. This is an error-path guard: it passes on the
//!       current code and fails if the abandon on error is missing.
//!   T13 estate reclaim read failure. A read that decides whether there is anything
//!       to reclaim (the `corpus_provider_basis` lookup) fails after the reclaim
//!       found the `lsa-v1` orphan. The original error reaches the caller and the
//!       orphan is abandoned, so `lsa-v1` is no longer building.
//!   T14 estate reclaim with nothing to reclaim. With no `lsa-v1` provider row, no
//!       serving `lsa-v1` vectors and no building shadow, the reclaim returns Ok,
//!       begins no shadow and writes no registry row.
//!   T15 reclaim then begin. After a reclaim and a reopen, the next `lsa-v1`
//!       begin issues a number above every number issued before, the reclaim's
//!       own published generation included, and storage serves that generation.
//!   T16 repeat reclaim. A second reclaim after a completed one begins nothing:
//!       nothing is building, storage still serves the first reclaim's generation P,
//!       and the next begin issues P + 1.
//!   T17 leftover provider row. An `lsa-v1` coverage row with no basis row and no
//!       registry row is something to reclaim; the reclaim deletes it.
//!   T18 orphan with no provider rows. An `lsa-v1` building shadow alone is
//!       something to reclaim; the reclaim ends it and publishes its generation G.
//!   T19 serving vectors with no provider row. `lsa-v1` vectors at the serving
//!       generation S are something to reclaim; the reclaim leaves no `lsa-v1`
//!       vector row at its new serving generation, which is above S.
//!
//! Each orphan is begun on a VectorStore. The estate is then reopened over a new
//! SqliteStorage and a new VectorStore before the owning job runs.
//!
//! Storage: on-disk SQLite (RAII scratch directory), the backend production uses.
//!
//! The tests live in `shadow_reclaim_guard_scoped_lsa_tests/`, grouped by
//! operation; `support.rs` holds the shared estate helpers and
//! `faulting_storage.rs` the T13 read-fault storage.

mod support;
mod faulting_storage;
mod singleton_terms;
mod wing_build;
mod estate_reclaim;
mod reclaim_numbering;
