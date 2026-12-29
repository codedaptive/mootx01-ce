// grant.rs — Grant, the grant row, with its canonical signing payload and the
// stored-instant rounding issue applies.

use persistence_kit::timestamp::clamp_round_trip_ms;
use substrate_types::epoch_millis::epoch_millis_from_secs;
use uuid::Uuid;

use super::signing_format::{format_f64_payload, reference_date_seconds};
use super::{CustodyMode, GrantLifetime, GrantScope, ReSharePermission};

/// A grant row.
///
/// `issued_at` is Unix epoch seconds (1970-01-01 00:00:00 UTC). It persists as
/// an ISO-8601 timestamp, which does not depend on the epoch used here.
#[derive(Debug, Clone, PartialEq)]
pub struct Grant {
    pub id: Uuid,
    pub grantee_estate_id: Uuid,
    pub scope: GrantScope,
    pub content_level: i64,
    pub lifetime: GrantLifetime,
    pub custody_mode: CustodyMode,
    pub re_share_permission: ReSharePermission,
    pub inference_remaining_budget: f64,
    pub issued_at: f64,     // Unix epoch seconds
    pub signature: Vec<u8>,
}

impl Grant {
    /// The canonical signing payload.
    ///
    /// Pipe-delimited UTF-8 string of all grant fields except the signature.
    /// `issued_at` is passed in Unix seconds and written as Apple
    /// reference-date seconds, the epoch of the cross-port signing token
    /// (R-22).
    pub fn canonical_payload(
        id: Uuid,
        grantee_estate_id: Uuid,
        scope: &GrantScope,
        content_level: i64,
        lifetime: &GrantLifetime,
        custody_mode: &CustodyMode,
        re_share_permission: &ReSharePermission,
        inference_remaining_budget: f64,
        issued_at: f64,
    ) -> Vec<u8> {
        let fields = [
            "grant-v1".to_string(),
            id.to_string().to_uppercase(),
            grantee_estate_id.to_string().to_uppercase(),
            scope.signing_token(),
            content_level.to_string(),
            lifetime.signing_token(),
            custody_mode.signing_token().to_string(),
            re_share_permission.signing_token().to_string(),
            format_f64_payload(inference_remaining_budget),
            format_f64_payload(reference_date_seconds(issued_at)),
        ];
        fields.join("|").into_bytes()
    }

    /// The instant the grant store keeps for `unix` seconds in its timestamp
    /// columns (`issued_at`, `decay_started_at`): the whole millisecond the
    /// store writes (`epoch_millis_from_secs`, clamped to the round-trip bounds
    /// as the backends clamp, PERSISTENCEKIT_SPEC I-3) read back as `ms / 1000`.
    /// A grant is issued with its instants at this value, so what a signer signs
    /// is what a store round trip returns and the grant verifies after it is
    /// read back (R-22).
    pub fn stored_instant(unix: f64) -> f64 {
        clamp_round_trip_ms(epoch_millis_from_secs(unix)) as f64 / 1000.0
    }

    /// The signing payload for this grant (delegates to `canonical_payload`).
    pub fn signing_payload(&self) -> Vec<u8> {
        Self::canonical_payload(
            self.id,
            self.grantee_estate_id,
            &self.scope,
            self.content_level,
            &self.lifetime,
            &self.custody_mode,
            &self.re_share_permission,
            self.inference_remaining_budget,
            self.issued_at,
        )
    }
}
