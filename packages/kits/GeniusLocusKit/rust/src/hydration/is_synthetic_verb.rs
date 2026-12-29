// hydration/is_synthetic_verb.rs — the six grant-lifecycle and sensitivity-unlock verbs and the
// bitmap-slot convention their audit events use.

use crate::audit::UnifiedAuditVerb;
// MARK: - Synthetic (non-drawer) audit entries — RUST-AUDIT-DURABILITY
//
// Grant-lifecycle (`GrantIssued`/
// `GrantRevoked`) and sensitivity-unlock (`SensitivityGrantIssued`/
// `SensitivityGrantDenied`/`SensitivityGrantRevoked`/
// `SensitivityReadUnderGrant`) events are not drawer mutations — they have
// no `adjective`/`operational`/`provenance` bitmap columns to diff. Both
// the durable-write side (`EstateCoordinator::append_sensitivity_audit_entry`,
// `append_grant_audit_entry` in coordinator/) and the read-back side in this module
// repurpose the event's bitmap slots as a `(kind, payload)` pair instead of
// real column state: `adjective` carries the payload, `provenance` carries
// the type discriminant, `operational` is always 0/unused.

/// The six verbs that describe a grant-lifecycle or sensitivity-unlock
/// event rather than a drawer mutation.
pub(crate) fn is_synthetic_verb(verb: UnifiedAuditVerb) -> bool {
    matches!(
        verb,
        UnifiedAuditVerb::GrantIssued
            | UnifiedAuditVerb::GrantRevoked
            | UnifiedAuditVerb::SensitivityGrantIssued
            | UnifiedAuditVerb::SensitivityGrantDenied
            | UnifiedAuditVerb::SensitivityGrantRevoked
            | UnifiedAuditVerb::SensitivityReadUnderGrant
    )
}
