// audit_durability_grant_sensitivity.rs — RUST-AUDIT-DURABILITY coverage.
//
// `sensitivity_audit_verbs.rs` covers the LIVE (never-reopened) in-memory
// read path for the four sensitivity unlock verbs. `grants_parity.rs`
// covers the grant subsystem's crypto/store mechanics but never asserted an
// audit entry at all (there was none to assert — `issue_grant`/`revoke_grant`
// appended nothing). Neither file exercises what happens to either verb
// family's audit entries across an estate close + reopen.
//
// These tests close that gap: build an estate, write a sensitivity-unlock and
// a grant-lifecycle entry, flush the estate's storage to a durable SQLite
// backend (the moral equivalent of a clean app-level close), then hydrate a
// FRESH `EstateCoordinator` + FRESH in-memory backend from that SQLite file
// (the moral equivalent of relaunch) and assert the entries are still there,
// under the correct verb — not silently dropped, and not collapsed to
// `.Mutate` by a verb-string round-trip gap.
//
// Companion coverage:
//   - sensitivity_audit_verbs.rs — live-session read-back, verb-per-field
//     assertions, malformed-drawer-id refusal.
//   - grants_parity.rs (GRT-03/04/05/06/07) — grant crypto/store mechanics,
//     no audit assertions.
//   - hydrate_parity.rs — drawer/KGFact/MatrixTier hydration equivalence,
//     no sensitivity/grant audit coverage.

mod close_reopen;
mod support;
mod verb_round_trip;
