// EstatePreferenceRow: a row of the estate preferences table, and its stored key.

/// A row of the estate preferences table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EstatePreferenceRow {
    /// The cross-encoder recall effort (`CrossEncoderEffort`).
    RecallEffort,
    /// The cross-encoder candidate pick (`CandidatePick`).
    RecallCandidatePick,
    /// The local judge stage switch, `on` or `off` (`FactJudgeSwitch`).
    FactJudge,
    /// The finder router's threshold mode, `bins` or `curves`.
    FactThresholdMode,
    FactReceiptBypass,
    /// The Tiny extractor's preferred compute unit, `gpu` or `neural_engine`;
    /// unset is `gpu`. The compute ladder still applies below it. Never in
    /// `config.json`, so not in `MOVED_FROM_SETTINGS`.
    FactExtractorUnit,
    /// The user's TypeSafe API key for the Jev judge. Secret: never printed,
    /// logged, audited or returned by any read surface; only whether it is set.
    JevJudgeKey,
    /// The Jev judge switch, `on` or `off`; unset is off.
    JevJudgeSwitch,
}

impl EstatePreferenceRow {
    /// Every row, in declaration order.
    pub const ALL: [EstatePreferenceRow; 8] = [
        Self::RecallEffort,
        Self::RecallCandidatePick,
        Self::FactJudge,
        Self::FactThresholdMode,
        Self::FactReceiptBypass,
        Self::FactExtractorUnit,
        Self::JevJudgeKey,
        Self::JevJudgeSwitch,
    ];

    /// The rows only `set_jev_judge` writes: each write is audited and the key
    /// is checked against the estate's protection there.
    pub const JEV_ROWS: [EstatePreferenceRow; 2] = [Self::JevJudgeKey, Self::JevJudgeSwitch];

    /// The rows `mootx01 upgrade` copies out of `config.json`, each with the
    /// section and key it reads there. The Jev rows were never in JSON.
    pub const MOVED_FROM_SETTINGS: [(EstatePreferenceRow, &'static str, &'static str); 4] = [
        (Self::RecallEffort, "recall", "effort"),
        (Self::RecallCandidatePick, "recall", "candidate_pick"),
        (Self::FactJudge, "fact_extraction", "judge"),
        (Self::FactThresholdMode, "fact_extraction", "threshold_mode"),
    ];

    /// The stored key.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::RecallEffort => "recall.effort",
            Self::RecallCandidatePick => "recall.candidate_pick",
            Self::FactJudge => "fact_extraction.judge",
            Self::FactThresholdMode => "fact_extraction.threshold_mode",
            Self::FactReceiptBypass => "fact_extraction.receipt_bypass",
            Self::FactExtractorUnit => "fact_extraction.extractor_unit",
            Self::JevJudgeKey => "fact_judge_jev.key",
            Self::JevJudgeSwitch => "fact_judge_jev.switch",
        }
    }

    /// The row `key` names exactly, or `None` (a later build's row).
    pub fn parse(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|row| row.as_str() == key)
    }
}
