// scoped_lsa/derived_signal_rebuild_report.rs — DerivedSignalRebuildReport, what a derived-signal
// rebuild built, skipped and left owed.

use super::OwedDerivedSignal;

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DerivedSignalRebuildReport {
    pub touched_wings: Vec<String>,
    pub rebuilt_wings: Vec<String>,
    pub lexicon_wings: Vec<String>,
    /// Touched wings whose lexicon was already current (its stored membership
    /// revision matches the wing's admitted cohort and it is not dirty): left
    /// as they were, neither built nor owed.
    #[serde(default)]
    pub current_lexicon_wings: Vec<String>,
    pub topic_rooms: Vec<String>,
    pub owed_topic_rooms: Vec<String>,
    /// Every signal of a touched wing or room that was refused or failed.
    /// Non-empty only when `completed` is false.
    #[serde(default)]
    pub owed_signals: Vec<OwedDerivedSignal>,
    pub completed: bool,
}

impl DerivedSignalRebuildReport {
    pub(super) fn owe(&mut self, scope_id: &str, lane: &str, reason: impl Into<String>) {
        self.completed = false;
        self.owed_signals.push(OwedDerivedSignal { scope_id: scope_id.to_string(),
            lane: lane.to_string(), reason: reason.into() });
    }
}
