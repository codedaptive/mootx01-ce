//! `V2OwedSignal`: one owed derived signal on the wire.

/// One owed derived signal on the wire: the wing or room id, the lane
/// (`lsa`, `lexicon`, `topics`) and the cause.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct V2OwedSignal { pub scope_id: String, pub lane: String, pub reason: String }
