//! The knowledge and journal family over the real lower
//! (`CoordinatorKnowledgeJournalLower`) on a live in-memory estate. The
//! service-level tests use a test authority that admits the session's
//! default estate at the selected surface's ceiling (`Elevated`, no
//! exportable-only filter). The refusal matrix goes through the real
//! dispatcher. The fake-lower service tests stay in
//! `aria_v2_knowledge_journal_tests.rs`.
//!
//! The tests live in `aria_v2_knowledge_journal_live_tests/`, one file per
//! behaviour; the shared helpers are in `aria_v2_knowledge_journal_live_tests/support.rs`.

mod support;
mod connection_proposals;
mod connection_search;
mod fact_search_selectors;
mod fact_retirement;
mod dispatcher_refusals;
