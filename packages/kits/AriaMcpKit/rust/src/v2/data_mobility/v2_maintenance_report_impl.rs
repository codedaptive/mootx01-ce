//! `impl V2MaintenanceReport`: the receipt of a rebuild, and of a tail that
//! could not run.

use super::{V2MaintenanceReport, V2OwedSignal};

impl V2MaintenanceReport {
    pub fn from_rebuild(report: genius_locus_kit::scoped_lsa::DerivedSignalRebuildReport,
                        scope: &str, lanes: &str, topics: &str) -> Self {
        let owed_signals: Vec<_> = report.owed_signals.into_iter().map(|owed| V2OwedSignal {
            scope_id: owed.scope_id, lane: owed.lane, reason: owed.reason }).collect();
        Self { scope: scope.into(), lanes: lanes.into(), topics: topics.into(), completed: report.completed,
            touched_wing_count: report.touched_wings.len(), touched_wings: report.touched_wings,
            rebuilt_wing_count: report.rebuilt_wings.len(), rebuilt_wings: report.rebuilt_wings,
            lexicon_wing_count: report.lexicon_wings.len(), lexicon_wings: report.lexicon_wings,
            topic_room_count: report.topic_rooms.len(), topic_rooms: report.topic_rooms,
            owed_topic_room_count: report.owed_topic_rooms.len(), owed_topic_rooms: report.owed_topic_rooms,
            owed_signal_count: owed_signals.len(), owed_signals, failure: None,
            lsa_lane: (!genius_locus_kit::scoped_lsa::WING_LSA_ENABLED).then(|| "disabled".to_owned()) }
    }
    /// The receipt of a tail that could not run after the rows were written:
    /// incomplete, nothing rebuilt, and the cause.
    pub fn failed(scope: &str, lanes: &str, topics: &str, cause: impl Into<String>) -> Self {
        let mut report = Self::from_rebuild(Default::default(), scope, lanes, topics);
        report.completed = false;
        report.failure = Some(cause.into());
        report
    }
}
