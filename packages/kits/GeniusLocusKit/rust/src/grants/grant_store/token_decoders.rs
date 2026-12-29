// token_decoders.rs — GrantStore's decoders of the persisted `custody_mode` and
// `reshare` discriminant tokens.

use super::super::grant::{CustodyMode, DecayPolicy, DriftRate, ReSharePermission};
use super::{GrantStore, GrantStoreError};

impl GrantStore {
    /// Reconstruct the custody mode from its persisted discriminant token.
    ///
    /// Mode 3 (decay-derived) is no-vault BY DESIGN (Appendix B.3 no-vault
    /// posture): the issuer derives the scope key, returns it to the caller,
    /// and retains NOTHING — the caller holds the K-of-N shares. The issuer
    /// therefore correctly does NOT persist threshold/total_shares/drift_rate;
    /// there is no issuer-side custody record to round-trip. Mode 3 decodes with
    /// placeholder associated values (`threshold=0`, `total_shares=0`,
    /// `DriftRate::Slow`, `experimental_ip_clearance_confirmed=true`) precisely
    /// because the authoritative copy lives with the caller, not the store —
    /// this is the intended posture, NOT a schema defect. Callers must not treat
    /// decoded mode-3 grants as authoritative for the associated value fields.
    /// Future custody metadata belongs in the `ext` slot, not in new typed
    /// columns, so it needs no migration.
    ///
    /// Mode 4 (`TimeAging`) round-trips its decay policy through the dedicated
    /// `decay_half_life`, `decay_started_at`, and `decay_floor` columns
    /// (passed here as `half_life`, `started_at`, `floor`). The legacy
    /// `"physicalDecay"` token is an alias for the same mode-4 slot and decodes
    /// into `TimeAging`; a legacy row is migrated, never refused.
    ///
    /// Documented defaults for a mode-4 row with NULL decay columns (a legacy
    /// `physicalDecay` row): the decay clock starts at `issued_at`, the
    /// half-life is `DecayPolicy::DEFAULT_HALF_LIFE_SECONDS` (30 days), and the
    /// floor is `0`.
    pub(super) fn decode_custody_mode(
        token: &str,
        half_life: Option<i64>,
        started_at: Option<f64>,
        floor: Option<i64>,
        issued_at: Option<f64>,
    ) -> Result<CustodyMode, GrantStoreError> {
        match token {
            "mediated"     => Ok(CustodyMode::Mediated),
            "handedOver"   => Ok(CustodyMode::HandedOver),
            "decayDerived" => Ok(CustodyMode::DecayDerived {
                threshold: 0,
                total_shares: 0,
                drift_rate: DriftRate::Slow,
                experimental_ip_clearance_confirmed: true,
            }),
            // `physicalDecay` is the legacy mode-4 token; it aliases `timeAging`.
            "timeAging" | "physicalDecay" => Ok(CustodyMode::TimeAging(DecayPolicy {
                half_life_seconds: half_life.unwrap_or(DecayPolicy::DEFAULT_HALF_LIFE_SECONDS),
                started_at: started_at.or(issued_at).unwrap_or(0.0),
                floor: floor.unwrap_or(0),
            })),
            other => Err(GrantStoreError::CorruptRow(
                format!("unrecognized custody_mode '{other}'")
            )),
        }
    }

    /// Decode re-share permission from its persisted discriminant token.
    pub(super) fn decode_reshare(token: &str) -> Result<ReSharePermission, GrantStoreError> {
        match token {
            "none"      => Ok(ReSharePermission::None),
            "withAudit" => Ok(ReSharePermission::WithAudit),
            "free"      => Ok(ReSharePermission::Free),
            other => Err(GrantStoreError::CorruptRow(
                format!("unrecognized reshare '{other}'")
            )),
        }
    }
}
