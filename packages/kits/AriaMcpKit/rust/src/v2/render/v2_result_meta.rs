use crate::v2::operation::V2OperationEffect;

/// Metadata shared by every typed v2 result envelope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2ResultMeta {
    pub build_id: String,
    pub capability_digest: String,
    pub effect: V2OperationEffect,
    pub completeness: String,
}
