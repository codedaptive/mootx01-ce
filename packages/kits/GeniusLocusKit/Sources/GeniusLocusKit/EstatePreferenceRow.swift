// EstatePreferenceRow.swift — GeniusLocusKit
//
// A row of the estate preferences table (the table: EstatePreferenceTable.swift).

import Foundation
import PersistenceKit
import SubstrateTypes

/// A row of the estate preferences table.
public enum EstatePreferenceRow: String, Sendable, CaseIterable, Equatable {
    /// The cross-encoder recall effort (`CrossEncoderEffort`).
    case recallEffort = "recall.effort"
    /// The cross-encoder candidate pick (`CrossEncoderCandidatePick`).
    case recallCandidatePick = "recall.candidate_pick"
    /// The local judge stage switch, `on` or `off` (`FactJudgeSwitch`).
    case factJudge = "fact_extraction.judge"
    /// The finder router's threshold mode, `bins` or `curves`.
    case factThresholdMode = "fact_extraction.threshold_mode"
    case factReceiptBypass = "fact_extraction.receipt_bypass"
    /// The Tiny extractor's preferred compute unit, `gpu` or `neural_engine`;
    /// unset is `gpu`. The compute ladder still applies below it. Never in
    /// `config.json`, so not in `movedFromSettings`.
    case factExtractorUnit = "fact_extraction.extractor_unit"
    /// The user's TypeSafe API key for the Jev judge. Secret: never printed,
    /// logged, audited or returned by any read surface; only whether it is set.
    case jevJudgeKey = "fact_judge_jev.key"
    /// The Jev judge switch, `on` or `off`; unset is off.
    case jevJudgeSwitch = "fact_judge_jev.switch"

    /// The rows only `setJevJudge` writes: each write is audited and the key
    /// is checked against the estate's protection there.
    public static let jevRows: Set<EstatePreferenceRow> = [.jevJudgeKey, .jevJudgeSwitch]

    /// The rows `mootx01 upgrade` copies out of `config.json`, each with the
    /// section and key it reads there. The Jev rows are not in `config.json`.
    public static let movedFromSettings: [(row: EstatePreferenceRow, section: String, key: String)] = [
        (.recallEffort, "recall", "effort"),
        (.recallCandidatePick, "recall", "candidate_pick"),
        (.factJudge, "fact_extraction", "judge"),
        (.factThresholdMode, "fact_extraction", "threshold_mode"),
    ]
}
