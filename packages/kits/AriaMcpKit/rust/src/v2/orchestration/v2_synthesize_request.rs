//! The decoded `moot_synthesize` arguments.
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2SynthesizeRequest {
    pub query: Option<String>,
    pub filter: Option<String>,
    /// Wing scope, like every recall operation: absent means the whole
    /// estate; present, the candidate pool is the named wing only.
    pub wing: Option<String>,
    pub limit: Option<usize>,
    pub estate_id: Option<Uuid>,
}
