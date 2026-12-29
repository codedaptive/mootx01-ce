// hydration/verb_from_str.rs — maps the substrate's verb string to the unified log's verb.

use crate::audit::UnifiedAuditVerb;
/// Map the substrate's free-form verb string to the unified log's verb enum.
/// Unknown verbs collapse to `.Mutate` (safe default for "a bitmap changed").
///
/// "tombstone" is the RowVerb the AuditGate seals for an expunge
/// (RowVerb::Tombstone.rawValue == "tombstone"). It maps to `.Expunge`
/// because that is the ARIA-level verb the operation represents. The
/// substrate uses the lower-level automaton term; the unified log uses
/// the ARIA noun–verb vocabulary.
///
/// "expungeOrphan" is written by `seal_expunge_orphan_audit` when the
/// storage half of an expunge succeeded but the cross-kit vector delete
/// (step 2) failed. It also maps to `.Expunge` so audit projection
/// consumers see the storage-level expunge in both the success and
/// orphan cases. Consumers that need to distinguish a clean expunge from
/// a partial one must read the substrate audit trail directly (the verb
/// string is preserved there as-is).
///
/// Grant-lifecycle (`EstateCoordinator::issue_grant`/`revoke_grant`, via
/// coordinator/'s `append_grant_audit_entry`) and sensitivity-unlock
/// (`append_sensitivity_audit_entry`, out-of-band sensitivity grants) events
/// write their case's `raw_value()` verbatim as the durable event's `verb`
/// string. These six cases are the read-back symmetric to that write; they
/// keep a recovered synthetic entry off the three-column bitmap-diff path.
pub(super) fn verb_from_str(s: &str) -> UnifiedAuditVerb {
    match s {
        "capture"        => UnifiedAuditVerb::Capture,
        "withdraw"       => UnifiedAuditVerb::Withdraw,
        "tombstone"      => UnifiedAuditVerb::Expunge,   // AuditGate seals expunge as RowVerb::Tombstone
        "expungeOrphan"  => UnifiedAuditVerb::Expunge,   // cross-kit delete failed; storage half succeeded
        "expunge"        => UnifiedAuditVerb::Expunge,   // legacy / direct verb string (unused by current gate)
        "reanchor"       => UnifiedAuditVerb::Reanchor,
        "learn"          => UnifiedAuditVerb::Learn,
        "propose"        => UnifiedAuditVerb::Propose,
        "associate"      => UnifiedAuditVerb::Associate,
        "migrate"        => UnifiedAuditVerb::Migrate,
        "dreamCompact"   => UnifiedAuditVerb::DreamCompact,
        "grantIssued"               => UnifiedAuditVerb::GrantIssued,
        "grantRevoked"              => UnifiedAuditVerb::GrantRevoked,
        "sensitivityGrantIssued"    => UnifiedAuditVerb::SensitivityGrantIssued,
        "sensitivityGrantDenied"    => UnifiedAuditVerb::SensitivityGrantDenied,
        "sensitivityGrantRevoked"   => UnifiedAuditVerb::SensitivityGrantRevoked,
        "sensitivityReadUnderGrant" => UnifiedAuditVerb::SensitivityReadUnderGrant,
        _                => UnifiedAuditVerb::Mutate,
    }
}
