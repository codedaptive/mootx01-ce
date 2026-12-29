//! Deterministic coaching block renderer for the Moot Modes periodic coaching system.
//!
//! ## Tone contract
//!
//! Positive-reinforcement shape: praise the parts done right by
//! name, then ONE improvement framed as friendly confidence ("I bet next time…").
//! Never scolding, never more than one suggestion per block. ~80 token cap.
//!
//! ## Template selection
//!
//! Templates are selected deterministically from the session's call counters.
//! No LLM is involved. The first matching template wins; the fallback always fires.
//!
//! ## Golden pin
//!
//! `render_block` is the entry point tested by the Rust `modes_tests.rs` and
//! the Swift `PeriodicCoachTests.swift`. Both read the shared golden-pin fixture
//! at `Tests/Conformance/modes_coaching_fixture.json` and assert byte-identical
//! output. If either port diverges, its golden-pin test fails.
//!
//! ## Block format
//!
//! ```text
//! [Moot coaching · call N]
//! <praise sentence>
//! <one improvement sentence framed as "I bet …">
//! Modes available: <attribution breakdown>.
//! ```
//!
//! The pieces live under `periodic_coach/`, one item per file.

mod render_block;
mod select_template;

pub use render_block::render_block;
