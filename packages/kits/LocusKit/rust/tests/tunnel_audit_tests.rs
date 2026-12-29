//! Audited tunnel insert and unretire (LOCUSKIT_SPEC I-8). Each verb is one
//! serializable source transaction: the authoritative read, the gate, the row
//! write and one transaction-local audit event commit together or not at all.
//!
//! The behaviour names are the Swift twins' names in snake_case
//! (`Tests/LocusKitTests/TunnelAuditTests.swift`). Each behaviour runs on the
//! native InMemory and SQLite backends unless its note says otherwise.
//!
//! The faults are a storage wrapper, `RefusingStorage`, over the native storage.
//! It refuses one targeted tunnel audit event on both append routes (single and
//! batch, direct and through the transaction view), or one targeted tunnel row
//! insert or update. The wrapper is handed to `InMemoryDrawerStore::with_dyn_storage`,
//! which exists under the `test-seams` feature, so this module runs with
//! `--features test-seams`. The post-write failure on both backends is also the
//! observer finish fault, which runs inside the transaction.
//!
//! The clock is an injected HLC generator, so the event's physical time is the
//! call's `now`, not the wall clock.
//!
//! The tests live under `tunnel_audit_tests/`, one file per behaviour group;
//! `support.rs` holds the stores, tunnel builders, audit readers, the finish
//! observer and the fault wrapper.

mod support;
mod insert_audit;
mod refusal_rollback;
mod unretire_audit;
mod genesis_and_validation;
mod uuid_identity;
mod uuid_text_boundary;
mod clock_sequence;
mod layout_and_legacy;
mod observer_and_forwarding;
mod telemetry;
