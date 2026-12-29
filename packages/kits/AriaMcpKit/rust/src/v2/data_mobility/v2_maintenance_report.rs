//! `V2MaintenanceReport`: the derived-signal maintenance receipt.

use super::V2OwedSignal;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct V2MaintenanceReport {
    pub scope: String, pub lanes: String, pub topics: String, pub completed: bool,
    pub touched_wings: Vec<String>, pub touched_wing_count: usize,
    pub rebuilt_wings: Vec<String>, pub rebuilt_wing_count: usize,
    pub lexicon_wings: Vec<String>, pub lexicon_wing_count: usize,
    pub topic_rooms: Vec<String>, pub topic_room_count: usize,
    pub owed_topic_rooms: Vec<String>, pub owed_topic_room_count: usize,
    /// Signals of touched wings and rooms that were refused or failed, each
    /// with its cause. Defaulted so a receipt stored before these fields
    /// existed still reads back.
    #[serde(default)] pub owed_signals: Vec<V2OwedSignal>,
    #[serde(default)] pub owed_signal_count: usize,
    /// Set when the derived-signal tail could not run at all after the
    /// caller's rows were written, or when a palace import's fact-vector pass
    /// failed after its rows were written; the cause text (the pass's cause
    /// when both happen). Absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")] pub failure: Option<String>,
    /// `"disabled"` while wing LSA is switched off (`WING_LSA_ENABLED`), so the
    /// receipt says no wing LSA work was done; absent while it is on.
    #[serde(default, skip_serializing_if = "Option::is_none")] pub lsa_lane: Option<String>,
}
