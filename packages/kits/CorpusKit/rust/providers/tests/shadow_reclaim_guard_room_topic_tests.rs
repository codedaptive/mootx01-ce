//! shadow_reclaim_guard_room_topic_tests.rs
//!
//! Index of the tests for CorpusKit SPEC B-30 on `RoomTopicStore::build`,
//! which owns `nmf-v1/<room>`.
//!
//! Twin tests share one name across ports (R-14) with
//! ShadowReclaimGuardProviderTests (the ShadowReclaimGuardProviderTests*.swift files) for T6, T7 and T10.
//!
//! Vectors (CORPUSKIT_SPEC B-30; CORPUSKIT_INTERFACE "Owned building shadows"):
//!
//!   T6  room build resume. A completed build finds the orphan at G = S + 1 and
//!       publishes G, not G + 1, with no building entry left.
//!   T7  room build abandon. A build that returns before it begins its own shadow
//!       (a cohort below the minimum-sources floor, or a stillCurrent that
//!       reports the cohort changed) abandons the orphan. The serving generation
//!       stays at S.
//!   T10 room build error after resume. A build that resumes the orphan and then
//!       fails at its pre-publish recheck ends the orphan, and the serving
//!       generation stays at S. This is an error-path guard: it passes on the
//!       current code and fails if the abandon on error is missing.
//!
//! The cohort is the P07 room-topic fixture the p07 tests use, so the first
//! build is known to complete. Each orphan is begun on a VectorStore, then the
//! estate is reopened over a new SqliteStorage and a new VectorStore before the
//! owning build runs.
//!
//! Storage: on-disk SQLite (RAII scratch directory), the backend production uses.
//!
//! The tests live in `shadow_reclaim_guard_room_topic_tests/`, one file per
//! vector; `support.rs` holds the shared estate helpers and the P07 fixture
//! loader.

mod support;
mod orphan_resume;
mod early_return_abandon;
mod error_after_resume;
