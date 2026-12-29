//! `UpdateAdvisor`, the TTL-cached advisory; named `advisor.rs`, not `update_advisor.rs`, so the
//! folder module does not repeat its own name (clippy `module_inception`).

use std::sync::Mutex;
use std::time::{Duration, Instant};

mod methods;

/// Lazily-evaluated, TTL-cached "a newer release exists" advisory.
///
/// The mutex serializes concurrent ping/status calls on the cache so at
/// most one feed probe runs per expiry; the check closure is injected so
/// tests never touch the network.
pub struct UpdateAdvisor {
    /// Returns the newer-release tag (e.g. "v1.0.34") or None when the
    /// installed version is current OR the probe failed — both mean the
    /// same thing here: nothing to advise this window. Semver gating and
    /// the probe deadline live in the closure, not in the advisor.
    check: Box<dyn Fn() -> Option<String> + Send + Sync>,
    /// Installed semver (no leading v), echoed into the advisory line.
    installed: String,
    /// See `DEFAULT_TTL`; injectable for tests.
    ttl: Duration,
    /// True when MOOTX01_NO_UPDATE_CHECK disables the surface. Captured
    /// at construction: the daemon's environment is fixed for its
    /// lifetime, and a per-call getenv would just be noise.
    disabled: bool,
    /// Injectable clock so TTL expiry is testable without sleeping.
    clock: Box<dyn Fn() -> Instant + Send + Sync>,
    /// (when last probed, rendered advisory line or None). The stamp is
    /// written BEFORE the probe result is known so a failed probe is
    /// also rate-limited — otherwise an offline machine would retry on
    /// every ping.
    state: Mutex<Option<(Instant, Option<String>)>>,
}
