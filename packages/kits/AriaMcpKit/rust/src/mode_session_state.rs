//! Per-session mode sticky state and call counters for the modes coaching system.
//!
//! ## Thread safety
//!
//! `ModeSessionState` uses `std::sync::Mutex` for interior mutability, matching
//! the `Dispatcher`'s `&self` interface requirement. The Mutex wraps the inner
//! mutable state; the outer `ModeSessionState` is `Send + Sync`.
//!
//! ## Preference bitmap
//!
//! Bit 0 of `session_preference_bitmap` (i64) = `sticky_enabled` (default 1 = true).
//! No Bool stored fields — bitmap pattern per fleet-wide house-style rule.
//!
//! ## Extension points
//!
//! - Per-client-id sticky state for HTTP: the current implementation uses one
//!   shared state per `Dispatcher` instance (correct for stdio, advisory for HTTP).
//!   HTTP extension: wrap `Dispatcher` per-request and inject a fresh `ModeSessionState`.
//! - Preferences from the estate's `modes_config` setting (a GeniusLocusKit
//!   preferences-table row): `sticky_enabled` and `coaching_calls` are read at
//!   session start via
//!   `EstateCoordinator::provisioned_modes_config` and applied by
//!   `Dispatcher::tools_call` through `ModeSessionState::apply_preferences`.

mod coaching_snapshot;
pub use coaching_snapshot::CoachingSnapshot;

// The inner mutable state behind the session's Mutex, and its bitmap accessors.
mod mode_session_state_inner;
mod mode_session_state_inner_impl;
use mode_session_state_inner::ModeSessionStateInner;

// The session state and its impl parts; each part holds whole methods.
mod mode_session_state_coaching;
mod mode_session_state_new;
mod mode_session_state_preferences;
mod mode_session_state_record_call;
mod mode_session_state_type;
pub use mode_session_state_type::ModeSessionState;
