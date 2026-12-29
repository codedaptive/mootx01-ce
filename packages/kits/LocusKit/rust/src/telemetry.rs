//! LocusKit IntellectusLib self-report telemetry — cp-locuskit-report.
//!
//! This module provides the emit helper functions called at operation
//! boundaries in `DrawerStoreCore`. All emit calls go through the
//! `report!` macro from `intellectus_lib`, which is a no-op when
//! monitoring is disabled (the default). Each `report!` gates sample
//! construction with an `AtomicBool` load and branch; tag strings prepared
//! outside the macro and operation-entry latency clocks are not gated.
//!
//! ## Metric namespace
//!
//! `locuskit.<noun>.<field>` — consistent with `synapsekit.*` and
//! `neuronkit.*` used in sibling kits:
//!
//! - `locuskit.drawer.capture_latency_ms`   — wall time for ordinary capture,
//!   consolidation and fold-in
//! - `locuskit.drawer.capture_count`        — increment per successful ordinary
//!   capture, consolidation or fold-in
//! - `locuskit.drawer.query_latency_ms`     — wall time for drawer queries
//! - `locuskit.drawer.query_result_count`   — rows returned by drawer queries
//! - `locuskit.kgfact.add_count`            — increment per successful add_kg_fact
//! - `locuskit.kgfact.query_result_count`   — rows returned by KGFact queries
//! - `locuskit.tunnel.add_count`            — increment per raw or audited tunnel
//!   insert, or per created tunnel after a proposal batch commits
//!
//! ## Tags
//!
//! Every metric carries an `estate` tag (the estate UUID string) so
//! per-estate statistics are queryable and tests can filter by estate
//! to avoid cross-test pollution from concurrent runs. Query-path
//! metrics also carry a `query` tag labelling the query variant
//! (wing, estate-wide, bounded-scan, per-drawer, and timeline variants).
//!
//! ## Determinism contract
//!
//! The `now_secs` inputs use epoch seconds. Capture telemetry passes the
//! caller-supplied `now: i64` (epoch milliseconds) through `epoch_ms_to_secs`.
//! KG-fact and tunnel add telemetry converts the noun's `filed_at` the same way.
//! Read metrics use wall-clock epoch seconds sampled inside each `report!`
//! body (R-139's read-telemetry exemption), never an eager caller argument.
//! The `start` `Instant` is captured at operation entry (before I/O).
//! Elapsed is computed inside the `report!` body. Disabled monitoring skips
//! both timestamp sampling and elapsed calculation, not the entry `Instant`.
//!
//! ## Two emit calls per compound operation
//!
//! Operations like `add_drawer` emit both a latency metric and a count
//! metric. Each gets its own `report!` call — the enabled-path guard is
//! checked twice (two atomic loads), which is acceptable because both
//! are inside the same already-enabled monitoring window in practice.

mod emit_drawer_capture;
mod emit_drawer_query;
mod emit_kgfact_add;
mod emit_kgfact_query;
mod emit_tunnel_add;
mod epoch_ms_to_secs;

pub(crate) use self::emit_drawer_capture::emit_drawer_capture;
pub(crate) use self::emit_drawer_query::emit_drawer_query;
pub(crate) use self::emit_kgfact_add::emit_kgfact_add;
pub(crate) use self::emit_kgfact_query::emit_kgfact_query;
pub(crate) use self::emit_tunnel_add::emit_tunnel_add;
pub(crate) use self::epoch_ms_to_secs::epoch_ms_to_secs;
