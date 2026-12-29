//! Autonomic Governor tests.
//!
//! Tests use an injected clock (a monotonically-advancing SystemTime via
//! UNIX_EPOCH + Duration offset) so no wall-clock sleeps are needed.
//!
//! # Isolation
//!
//! Each test constructs an independent in-memory estate (via `make_governor`)
//! and invokes `tick(now)` directly. No wall-clock is read in the test path.
//!
//! # Coverage
//!
//! §1 Cadence — interval gating: first fires, before-interval None, at-boundary fires.
//! §2 Construction — governor is constructable and tick returns a GovernorReport.
//! §3 Stop flag — stop() causes run_loop to exit (using a thread + timeout).
//! §4 Live estate wiring — a dreaming fire writes a diary entry to the live store
//!    (proves the sinks write to the real estate, not a throwaway store).
//! §6 Topology snapshot — cadence, store write, fingerprint skip; and the pool
//!    reducer trigger (novel-token merge-back).
//! §7 Encode drain — production wiring.
//!
//! The tests live in `autonomic_governor_tests/`; `support.rs` holds the
//! hermetic pool paths, the in-memory governor builder and the dreaming-queue
//! seed.

mod support;
mod cadence;
mod stop_flag;
mod live_estate;
mod topology_cadence;
mod topology_store;
mod encode_drain;
mod pool_reduce;
