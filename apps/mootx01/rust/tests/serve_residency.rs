//! serve_residency.rs — the operator's `MOOTX01_RESIDENCY` value reaches the
//! process-wide resident memory ledger (request resident-ledger-config).
//!
//! Admission in SynapseKit's VectorStore charges
//! `persistence_kit::ResidentMemoryLedger::shared()`, the one process-wide cap
//! (there is no per-estate cap), so a cap parsed from `MOOTX01_RESIDENCY`
//! only takes effect if `mootx01 serve` configures that ledger once at startup.
//! These tests pin `ServeResidency::parse`, in the same vectors as the Swift
//! port: the grammar, the refusals, and the refusal line text, which is the
//! Swift text verbatim (`ServeResidency.parse` in
//! `apps/mootx01/Sources/MootEstateOpen/ServeResidency.swift`).
//!
//! Startup once (serve's production code parses the value once and configures
//! the shared ledger once, ahead of the estate branch) is pinned by serve's
//! unit tests in `src/commands/serve/tests/residency_source_guard.rs`, which
//! read serve.rs and the files in serve/.
//!
//! The tests live in `serve_residency/`; shared setup is in `support`.

mod parse_accepted;
mod parse_refuses_malformed;
mod parse_refuses_unrecognised;
mod support;
