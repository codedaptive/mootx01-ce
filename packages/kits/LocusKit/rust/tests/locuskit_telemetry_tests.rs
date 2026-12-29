//! LocusKit telemetry integration tests.
//!
//! Tests are grouped by the section numbers below:
//!
//!   §1 Disabled gate: no metric emitted when monitoring is OFF.
//!   §2 Drawer capture: add_drawer emits capture_latency_ms + capture_count.
//!   §3 Drawer query: drawers_in_wing / all_drawers emit query metrics.
//!   §4 KGFact: add_kg_fact / kg_facts_for_drawer / all_kg_facts emit metrics.
//!   §5 Tunnel: add_tunnel emits tunnel.add_count.
//!   §6 Conformance: success and queried drawer IDs agree with monitoring on and off.
//!   §7 Event emission: Estate::capture / capture_tunnel / capture_batch emit StatSample::Event; consolidate and fold_in emit capture metrics.
//!   §8 Timestamps: add metrics carry the noun's filed_at; query metrics carry the wall clock.
//!
//! ## Global state isolation
//!
//! DrawerStoreCore operations call the telemetry module, which uses the
//! process-wide Intellectus singleton (enabled flag + installed sink).
//! Rust integration tests run in parallel by default.
//!
//! Tests that toggle the enabled flag, install a sink, or assert on sink
//! contents hold `crate::serial::global_lock()` for their entire duration.
//! Ordinary DrawerStore tests remain parallel: every sample assertion here
//! filters by the fresh store's unique estate UUID, including disabled-path
//! checks, so unrelated in-flight emissions cannot affect the result.
//!
//! The shared lock recovers poisoning so subsequent tests can still run.
//! `TelemetryReset` is declared after its guard and restores disabled +
//! NoOpSink before unlocking, on both success and assertion panic.
//!
//! The tests live in `locuskit_telemetry_tests/`, one file per section or behaviour;
//! the capturing sink, store and estate helpers and `TelemetryReset` are in `support.rs`.

mod support;
mod disabled_gate;
mod drawer_capture;
mod drawer_query;
mod kg_fact;
mod tunnel;
mod monitoring_on_off;
mod capture_drawer_event;
mod consolidate;
mod fold_in;
mod capture_tunnel_event;
mod capture_batch_event;
mod add_timestamps;
mod query_timestamps;
mod disabled_query_timestamps;
