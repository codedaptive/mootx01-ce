// audit/log/unified_audit_verb.rs — the audited verbs and their wire spellings.

// Key-custody verbs (`keyDecayed`, `physicalKeyDecayed`; federation
// disclosure controls Appendix B) are not carried by this enum: no writer emits them yet.
// `GrantIssued` / `GrantRevoked` are carried below, appended durably by
// `EstateCoordinator::issue_grant` / `revoke_grant`. The sensitivity verbs never
// collide with them: see `grant_verbs_never_collide_with_sensitivity_verbs` in
// tests/audit_durability_grant_sensitivity.rs.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum UnifiedAuditVerb {
    Capture,
    Recall,
    Mutate,
    Withdraw,
    Expunge,
    Reanchor,
    Learn,
    Propose,
    Associate,
    Migrate,
    DreamCompact,

    // Grant-lifecycle verbs, federation-reserved. Deliberately distinct
    // from the sensitivity unlock verbs below even though both are "synthetic"
    // (non-drawer-scoped) entries sharing one encode/decode convention
    // (`SyntheticAuditValueCodec`, hydration/synthetic_audit_value_codec.rs).
    GrantIssued,
    GrantRevoked,

    // Sensitivity unlock verbs. Deliberately NOT the federation
    // grantIssued/grantRevoked (a different concern). No expiry verb: expiry is
    // passive, carried in the issued record's `after_value` expiry timestamp
    // (out-of-band sensitivity grants §4).
    SensitivityGrantIssued,
    SensitivityGrantDenied,
    SensitivityGrantRevoked,
    SensitivityReadUnderGrant,
}

impl UnifiedAuditVerb {
    pub fn raw_value(&self) -> &'static str {
        match self {
            UnifiedAuditVerb::Capture => "capture",
            UnifiedAuditVerb::Recall => "recall",
            UnifiedAuditVerb::Mutate => "mutate",
            UnifiedAuditVerb::Withdraw => "withdraw",
            UnifiedAuditVerb::Expunge => "expunge",
            UnifiedAuditVerb::Reanchor => "reanchor",
            UnifiedAuditVerb::Learn => "learn",
            UnifiedAuditVerb::Propose => "propose",
            UnifiedAuditVerb::Associate => "associate",
            UnifiedAuditVerb::Migrate => "migrate",
            UnifiedAuditVerb::DreamCompact => "dreamCompact",
            // camelCase raw values are hashed into the content id; the spelling is wire format.
            UnifiedAuditVerb::GrantIssued => "grantIssued",
            UnifiedAuditVerb::GrantRevoked => "grantRevoked",
            UnifiedAuditVerb::SensitivityGrantIssued => "sensitivityGrantIssued",
            UnifiedAuditVerb::SensitivityGrantDenied => "sensitivityGrantDenied",
            UnifiedAuditVerb::SensitivityGrantRevoked => "sensitivityGrantRevoked",
            UnifiedAuditVerb::SensitivityReadUnderGrant => "sensitivityReadUnderGrant",
        }
    }
}
