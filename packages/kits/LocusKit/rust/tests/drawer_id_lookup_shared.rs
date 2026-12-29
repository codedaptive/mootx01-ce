//! Ordinary id lookups probe exact caller text plus uppercase and lowercase
//! UUID forms (LOCUSKIT_SPEC § ID binding). These gates share vectors and
//! cross-spelling expectations with `DrawerIDLookupSharedTests.swift`.
//! Backend-dependent gates use InMemory and SQLite; native UUID fixtures use
//! InMemory only, and the UTF-8-distinct touching gate uses SQLite only. The
//! union and missing-storage gates need no backend. Rust-generated UUID text is
//! lowercase and Swift-generated text is uppercase, so an estate can hold both.
//!
//! Where the Swift shape has no Rust twin, a gate runs the nearest public Rust
//! call and its comment says so: `activeTunnelsFrom(drawerId:)` is
//! `active_tunnels_from_sources`, `activeTunnelsTo` is `active_tunnels_touching`
//! with `Incoming`, and the batch tunnel read returns one list in filedAt order,
//! not a map keyed by the caller's spelling.
//!
//! A store error reads as an empty result or a zero count, so each gate fails at
//! its own assertion and not at an unwrap.
//!
//! The tests live in `drawer_id_lookup_shared/`, one file per behaviour; `support.rs` holds their shared setup.

mod support;
mod drawer_reads;
mod drawer_writes;
mod batched_reads;
mod tunnel_endpoints;
mod outline;
mod tunnel_sensitivity;
mod fact_source;
mod associations;
mod regrade_and_deletion;
mod inbound_lookups;
mod non_uuid_ids;
mod exact_physical_copy;
mod uuid_typed_inmemory;
mod guard_selection;
mod native_uuid_writes;
mod estate_batch_priority;
mod native_uuid_source_refs;
mod vague_expunge;
mod native_uuid_batches;
mod estate_batch_collision_fallback;
