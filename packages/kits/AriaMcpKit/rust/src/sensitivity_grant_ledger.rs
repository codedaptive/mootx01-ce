//! sensitivity_grant_ledger.rs — sensitivity unlock: daemon-RAM-only
//! grant state for the restricted/secret sensitivity tiers.
//!
//! Two independent tiers, with these expiry rules: restricted runs to the next
//! LOCAL midnight after grant; secret is a fixed 30-minute window, not sliding.
//! The grant state is RAM-only with no persistence: `Dispatcher::new` constructs
//! exactly one instance per `mootx01 serve` process, so "daemon restart = locked"
//! falls out of construction, not special-cased reset logic.
//!
//! Implementation notes:
//!
//! 1. Each tier's grant (expiry and grant id) sits behind its own `Mutex`, so
//!    the methods take `&self` and an id is never read with another grant's
//!    expiry.
//! 2. Rust has no default arguments, so the timezone rule is injected by a second
//!    function (`grant_restricted_in`) taking a `ZoneOffsetRule`;
//!    `grant_restricted` passes the host rule. Tests pin a zone through the
//!    injected form.
//!
//! Time unit: epoch-MILLISECONDS (`i64`) everywhere — matching
//! `dispatch::wall_now()`, the canonical "now" this crate's dispatch/recall
//! stack already uses (NOT `SurfacedRecallLedger`'s epoch-SECONDS, a
//! different, unrelated ledger with its own established convention).
//!
//! One item per file under `sensitivity_grant_ledger/`; this file declares
//! them and re-exports the public ones at their
//! `crate::sensitivity_grant_ledger::` paths.

mod grant;
mod host_utc_offset_seconds_at;
mod live;
mod next_local_midnight_ms;
mod sensitivity_grant_ledger_impl;
mod sensitivity_grant_ledger_type;
mod sensitivity_tier;
mod zone_offset_rule;
#[cfg(test)]
mod host_utc_offset_seconds_at_tests;
#[cfg(test)]
mod next_local_midnight_ms_tests;
#[cfg(test)]
mod sensitivity_grant_ledger_impl_tests;
#[cfg(test)]
mod sensitivity_grant_ledger_test_support;

pub use sensitivity_grant_ledger_type::SensitivityGrantLedger;
pub use sensitivity_tier::SensitivityTier;
pub use zone_offset_rule::ZoneOffsetRule;
