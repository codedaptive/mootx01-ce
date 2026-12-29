// audit/log/audit_tier.rs — the storage tier an audit entry came from.

/// Storage tier an audit entry originated from.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum AuditTier {
    Locus,
    Rag,
}

impl AuditTier {
    pub fn raw_value(&self) -> &'static str {
        match self {
            AuditTier::Locus => "locus",
            AuditTier::Rag => "rag",
        }
    }
}
