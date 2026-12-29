// intake.rs — Dual-Path Intake: capture→encode orchestration.
//
// A capture writes the LocusKit drawer row and, through this module, the
// drawer is also ingested into the estate's Corpus (BM25-indexed and
// embedded). That ingest is what feeds the semantic (BM25 + vector) recall
// lanes. Two paths:
//
//   • REGULAR: capture returns immediately; the drawer is enqueued
//     onto the Corpus's OWN ingest queue (`CorpusContentEngine::enqueue_change`); the
//     Corpus's drain worker pool ingests it. After the queue drains, the drawer
//     is BM25/vector searchable.
//
//   • IMPATIENT: capture ingests the drawer into the Corpus INLINE before
//     returning, skipping the queue — searchable the instant the write returns.
//
// LAYERING: the encode QUEUE + DRAIN + WORKER POOL + retry + job payload live in
// CorpusKit (a Corpus queues, drains, and encodes itself — see corpus-kit's
// content_engine_queue.rs). GeniusLocusKit is ONLY the orchestrator: it enqueues
// work into the Corpus (the missing-drawer encode jobs through
// `enqueue_missing_drawers`), and — through the Corpus's `on_encoded` callback
// wired at provision — rolls up the touched LocusKit rooms for the encoded
// drawers. GLK never performs the encode itself.
//
// D-A: the write mode is an EXECUTION OPTION on the write verb (a parameter on
//      `capture_with_mode`), not a field on CaptureFrame.
// G4:  the drawer is ingested with `source_id = drawer.id` so BM25/vector hits
//      hydrate back to the real Drawer row.

mod await_encode_drain;
mod backfill_ssc_facts;
mod capture_with_mode;
mod collect_reindex_jobs;
mod corpus_handle;
mod enqueue_missing_drawers;
mod enqueue_missing_pass;
mod estate_coordinator_commit_facts_backfill;
mod estate_coordinator_facts_backfill_debt;
mod estate_coordinator_prepare_facts_backfill_work;
mod facts_backfill_page_size;
mod facts_backfill_ran;
#[cfg(test)] mod facts_backfill_tombstone_tests;
mod facts_backfill_work;
mod finish_missing_drawers;
mod fold_impatient_capture_centroids;
mod ingest_drawer_into_corpus;
mod locus_drawer_content_source;
mod missing_drawer_plan;
mod missing_drawers_report;
mod plan_missing_drawers;
mod read_facts_page;
mod reindex_limits;
mod reindex_passes;
mod rollup_after_reindex;
mod run_facts_backfill;
mod set_reindex_pass_start_hook_for_tests;
mod sweep_reindex_missing;
mod unclassified_sentinel;
mod verb_fail;
mod write_facts_backfill;
mod write_mode;
mod write_ssc_facts;

pub(crate) use facts_backfill_page_size::facts_backfill_page_size;
#[cfg(any(test, feature = "test-seams"))]
pub use facts_backfill_page_size::set_facts_backfill_page_size_for_testing;
pub(crate) use facts_backfill_ran::FactsBackfillRan;
pub(crate) use facts_backfill_work::FactsBackfillWork;
pub use locus_drawer_content_source::LocusDrawerContentSource;
pub use missing_drawer_plan::MissingDrawerPlan;
pub use missing_drawers_report::MissingDrawersReport;
pub(crate) use read_facts_page::read_facts_page;
pub(crate) use run_facts_backfill::run_facts_backfill;
pub(crate) use write_facts_backfill::write_facts_backfill;
pub(crate) use unclassified_sentinel::UNCLASSIFIED_SENTINEL;
pub use write_mode::WriteMode;
pub(crate) use write_ssc_facts::write_ssc_facts;
