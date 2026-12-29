//! core/update_advisor.rs — index of the upstream-release advisory (pieces in
//! `core/update_advisor/`) for the resident
//! daemon's MCP orientation tools (`moot_estate_ping` / `moot_estate_status`).
//!
//! The daemon is
//! long-lived — releases ship while it is resident — so a startup-only
//! check (the `version_skew_advisory` pattern) would never notice a
//! release published after launch. This advisor is instead evaluated
//! lazily at ping/status time behind a TTL cache, so:
//!
//!   - the release feed is hit at most once per TTL (24h) per daemon,
//!     and only when an orientation tool is actually called;
//!   - every other MCP tool response is untouched (the non-annoying
//!     contract: one line, in the two session-orientation tools only);
//!   - failures are silent AND cached — an offline machine pays one
//!     bounded probe per TTL window, not one per ping.
//!
//! Network boundary: the injected check closure owns the daemon's only
//! recurring network call (production wiring passes a bounded
//! `release::latest_version_within` probe; tests inject a fake). The
//! whole surface is disabled by MOOTX01_NO_UPDATE_CHECK — the same
//! variable the Claude Code plugin's SessionStart update hook honors
//! (distribution/plugin/hooks/moot_update_check.py) — so one documented
//! switch turns off every update phone-home surface.

mod advisor;
mod default_ttl;
#[cfg(test)]
mod test_support;

pub use advisor::UpdateAdvisor;
pub use default_ttl::DEFAULT_TTL;
