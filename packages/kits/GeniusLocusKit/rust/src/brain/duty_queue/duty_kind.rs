// brain/duty_queue/duty_kind.rs — the duties with a queued form and their wire
// names and streams.

/// The duties with a queued form. The wire name is the stream suffix and the
/// `duty` extension on every job; the spelling is a wire contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DutyKind {
    SpanEncode,
    SubjectBackfill,
    FactsBackfill,
    FactExtraction,
    WingLexicon,
    LatticeScore,
    RoomTopics,
    RetrainBasis,
    /// Container-cohesion anomaly scoring for containers touched since
    /// their last scoring (anomaly_flag_sweep.rs); debt is the owed
    /// container count.
    AnomalySweep,
    /// Whole-room re-bin of rooms holding a container at or above
    /// `chest_placement::CAPACITY` (chest_rebin.rs); debt is the owed room
    /// count. ADR-026.
    ChestRebin,
    RootRebuild,
}

impl DutyKind {
    pub const ALL: [DutyKind; 11] = [
        DutyKind::SpanEncode,
        DutyKind::SubjectBackfill,
        DutyKind::FactsBackfill,
        DutyKind::FactExtraction,
        DutyKind::WingLexicon,
        DutyKind::LatticeScore,
        DutyKind::RoomTopics,
        DutyKind::RetrainBasis,
        DutyKind::AnomalySweep,
        DutyKind::ChestRebin,
        DutyKind::RootRebuild,
    ];

    /// Duties whose debt the resident pays on its own cadence. The retrain is
    /// queued on that cadence only while the corpus owes one and this open's
    /// last retrain did not degrade (`enqueue_owed_duties`).
    pub const RESIDENT: [DutyKind; 10] =
        [DutyKind::SpanEncode, DutyKind::SubjectBackfill, DutyKind::FactExtraction, DutyKind::WingLexicon, DutyKind::LatticeScore, DutyKind::RoomTopics, DutyKind::ChestRebin, DutyKind::AnomalySweep, DutyKind::RetrainBasis, DutyKind::RootRebuild];

    pub fn wire_name(self) -> &'static str {
        match self {
            DutyKind::SpanEncode => "span-encode",
            DutyKind::SubjectBackfill => "subject-backfill",
            DutyKind::FactsBackfill => "facts-backfill",
            DutyKind::FactExtraction => "fact-extraction",
            DutyKind::WingLexicon => "wing-lexicon",
            DutyKind::LatticeScore => "lattice-score",
            DutyKind::RoomTopics => "room-topics",
            DutyKind::RetrainBasis => "retrain-basis",
            DutyKind::AnomalySweep => "anomaly-sweep",
            DutyKind::ChestRebin => "chest-rebin",
            DutyKind::RootRebuild => "root-rebuild",
        }
    }

    /// The QueueKit stream this duty's jobs ride.
    pub fn stream_id(self) -> queuekit::StreamId {
        queuekit::StreamId(format!("duty-{}", self.wire_name()))
    }

    pub(crate) fn settles_own_census(self) -> bool {
        matches!(self, DutyKind::RoomTopics | DutyKind::WingLexicon | DutyKind::AnomalySweep | DutyKind::RetrainBasis)
    }

    pub(super) fn debt_driven(self) -> bool {
        self != DutyKind::RetrainBasis
    }

    pub(super) fn queues_on_debt(self) -> bool {
        self != DutyKind::FactsBackfill
    }
}
