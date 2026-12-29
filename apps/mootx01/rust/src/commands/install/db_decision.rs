// ── existing-database disposition (reinstall contract) ─────────────────────
//
// A reinstall over live data must never silently adopt OR silently destroy
// it. The contract:
//   Reuse   → the existing database stays THE default estate; the moot-mgr
//             history store is moved to the platform trash so the dashboard
//             re-registers only what the daemon actually serves.
//   Replace → the default estate files AND the moot-mgr store move to the
//             platform trash (recoverable); a fresh database is created on
//             first serve and is then the only estate moot-mgr knows.
// Named estates under databases/<name>/ are untouched by both branches —
// they are addressed by `mootx01 db`, not by the install flow.

/// What the reinstall phase decided. Factored out so the flag/prompt matrix
/// is unit-testable without a TTY.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum DbDecision {
    /// Proceed without touching anything (with the printed reason).
    Untouched(&'static str),
    /// Adopt the existing database; reset the moot-mgr store.
    Reuse,
    /// Trash the default estate + moot-mgr store for a fresh start.
    Replace,
    /// The user was asked to confirm destruction and did not type 'yes'.
    Aborted,
}
