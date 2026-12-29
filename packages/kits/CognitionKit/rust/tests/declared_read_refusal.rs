//! A refused or failed estate read inside a recipe is an error the caller
//! sees, never a default the recipe fills in (SPEC § 6, "A propagated
//! substrate failure": a failed read surfaces unchanged, never as a silent
//! empty result). PersistenceKit refuses undeclared reads, so a swallowed
//! read error would hide that refusal.
//!
//! Connected recall hydrates its walk-only survivors through the GLK verb
//! `EstateCoordinator::get_drawers_matching_frame` with the caller's filter
//! (SPEC § 4.13 step 5). A hydration error propagates as
//! `SubstrateError { operation: "get_drawers_matching_frame", .. }`, and a
//! walk-only id the caller's filter does not admit has no body, so it is
//! dropped rather than emitted with empty content (the Swift port's
//! `compactMap`).
//!
//! Grounded synthesis with the default tuning reads the estate-provisioned
//! recall tuning (`EstateCoordinator::provisioned_recall_tuning`). An error
//! from that read propagates as
//! `SubstrateError { operation: "provisioned_recall_tuning", .. }` instead of
//! falling back to the caller's default tuning.
//!
//! Estate setup follows `connected_recall_room/support.rs`: an `InMemoryDrawerStore`
//! behind `EstateCoordinator::open`, drawers filed through `coord.capture`,
//! and tunnels written straight to the store. The corruption fixture builds the
//! store with `InMemoryDrawerStore::with_storage` so the test keeps the backing
//! `InMemoryStorage` and can overwrite one stored column past the store's write
//! seam, as LocusKit's `r122_reader_agreement_tests/sp4_fact_query.rs` (`write_lineage`) does.

mod connected_recall_refusal;
mod grounded_synthesis_refusal;
mod support;
