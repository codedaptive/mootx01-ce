//! `SensitivityGrantLedger`'s grant, lock and read methods.

use locus_kit::adjectives::AdjectiveSensitivity;
use uuid::Uuid;

use super::grant::Grant;
use super::host_utc_offset_seconds_at::host_utc_offset_seconds_at;
use super::live::live;
use super::next_local_midnight_ms::next_local_midnight_ms;
use super::{SensitivityGrantLedger, SensitivityTier, ZoneOffsetRule};

impl SensitivityGrantLedger {
    /// Create a new, fully-locked ledger (both tiers ungranted).
    pub fn new() -> Self {
        Self::default()
    }

    /// Grant the `restricted` tier. Expires at the next LOCAL midnight
    /// strictly after `now_ms`, in the HOST timezone — the boundary is
    /// resolved against the zone's rules on the target local day, so a grant
    /// issued on one side of a DST transition still expires when local
    /// midnight actually occurs.
    pub fn grant_restricted(&self, now_ms: i64) {
        self.grant_restricted_in(now_ms, host_utc_offset_seconds_at);
    }

    /// `grant_restricted` with the timezone rule supplied explicitly, so a
    /// caller (in practice: a test) can pin the boundary regardless of which
    /// machine it runs on.
    ///
    /// Each grant mints a fresh grant id.
    pub fn grant_restricted_in(&self, now_ms: i64, zone: ZoneOffsetRule) {
        let id = Uuid::new_v4();
        let until_ms = next_local_midnight_ms(now_ms, zone);
        if let Ok(mut guard) = self.restricted.lock() {
            *guard = Some(Grant { until_ms, id });
        }
    }

    /// Grant the `secret` tier. Expires exactly 30 minutes after `now_ms`,
    /// fixed — a subsequent read under the grant does NOT extend it. Each
    /// grant mints a fresh grant id.
    pub fn grant_secret(&self, now_ms: i64) {
        let id = Uuid::new_v4();
        let until_ms = now_ms + 30 * 60 * 1000;
        if let Ok(mut guard) = self.secret.lock() {
            *guard = Some(Grant { until_ms, id });
        }
    }

    /// Drop all grants and their ids immediately, regardless of individual
    /// expiry (`mootx01 lock`).
    pub fn lock(&self) {
        if let Ok(mut guard) = self.restricted.lock() {
            *guard = None;
        }
        if let Ok(mut guard) = self.secret.lock() {
            *guard = None;
        }
    }

    /// `true` if a live (unexpired) restricted grant exists at `now_ms`.
    /// Fails closed: a poisoned mutex or absent grant reports ungranted.
    pub fn is_restricted_granted(&self, now_ms: i64) -> bool {
        live(&self.restricted, now_ms).is_some()
    }

    /// `true` if a live (unexpired) secret grant exists at `now_ms`.
    pub fn is_secret_granted(&self, now_ms: i64) -> bool {
        live(&self.secret, now_ms).is_some()
    }

    /// The widest live tier's sensitivity and grant id: secret's when secret
    /// is live, else restricted's, else `None`. An expired tier's id is never
    /// returned, and the sensitivity always equals `ceiling_sensitivity`.
    pub fn live_grant(&self, now_ms: i64) -> Option<(AdjectiveSensitivity, Uuid)> {
        live(&self.secret, now_ms)
            .map(|grant| (AdjectiveSensitivity::Secret, grant.id))
            .or_else(|| live(&self.restricted, now_ms).map(|grant| (AdjectiveSensitivity::Restricted, grant.id)))
    }

    /// The widest currently-live tier, or `None` if neither is granted.
    /// Secret is checked first (the wider tier).
    pub fn live_tier(&self, now_ms: i64) -> Option<SensitivityTier> {
        if self.is_secret_granted(now_ms) {
            Some(SensitivityTier::Secret)
        } else if self.is_restricted_granted(now_ms) {
            Some(SensitivityTier::Restricted)
        } else {
            None
        }
    }

    /// The effective sensitivity ceiling to inject into a recall frame's
    /// filter chain, expressed as the `AdjectiveSensitivity` ceiling value,
    /// or `None` when neither tier is granted (the caller injects nothing
    /// and `BitmapEvaluator`'s own default, `sensitivityAtMost(.elevated)`,
    /// applies unchanged).
    pub fn ceiling_sensitivity(&self, now_ms: i64) -> Option<AdjectiveSensitivity> {
        self.live_grant(now_ms).map(|(sensitivity, _)| sensitivity)
    }

    /// The live tier and its expiry epoch-millisecond timestamp, or `None`
    /// if neither tier is granted.
    ///
    /// Used by the `/api/control/grants` HTTP handler so the response can
    /// include `expiresAt` without the handler duplicating tier-priority logic.
    pub fn grant_state_snapshot(&self, now_ms: i64) -> Option<(SensitivityTier, i64)> {
        live(&self.secret, now_ms)
            .map(|grant| (SensitivityTier::Secret, grant.until_ms))
            .or_else(|| live(&self.restricted, now_ms).map(|grant| (SensitivityTier::Restricted, grant.until_ms)))
    }
}
