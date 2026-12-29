// RecallSettings.swift — GeniusLocusKit
//
// Two server settings the cross-encoder stage reads on every apply, kept as
// rows of the estate preferences table (`EstatePreferenceTable`):
//
//     recall.effort          = "medium"
//     recall.candidate_pick  = "legacy"
//
// - `effort` (`CrossEncoderEffort`: low, medium, high, ultra) sets the stage's
//   pool / head / spans (the level's table, CorpusKit) and the BM25 lane's
//   list cap (`bm25ListCap`). Unset means low, which keeps the default limits
//   and cap.
// - `candidate_pick` (score, legacy) chooses how the stage takes its pool
//   from the candidate buffer: `score` by the buffer's raw score, `legacy`
//   by each row's best lane rank (the round robin). Unset means score.
//
// They are server settings, not request arguments: no recall verb, rerank
// directive or recall tool argument carries them. The kit holds the values
// in memory (`setRecallSettings`); the product reads the served estate's rows
// once it is open (`installRecallSettings(for:)`), and `setRecallEffort` /
// `setCandidatePick` write the row and the running kit together, then read
// the row back. The `mootx01 recall-effort` / `candidate-pick` commands write
// the row only, so a running server takes a command's value at its next start.
//
// A row whose text names no value is a typed refusal naming the key; an
// absent row is unset. The settings file is not read for these values; the
// `mootx01 upgrade` step is what moves them out of `config.json`.
//
import CorpusKit
import Foundation

/// The two recall settings; `nil` is unset.
public struct RecallSettings: Sendable, Equatable {
    /// The settings section.
    public static let section = "recall"
    /// The effort key.
    public static let effortKey = "effort"
    /// The candidate pick key.
    public static let candidatePickKey = "candidate_pick"

    /// The effort values in level order, for hosts that quote them.
    public static var effortValues: [String] { CrossEncoderEffort.allCases.map(\.rawValue) }
    /// The candidate pick values, for hosts that quote them.
    public static var candidatePickValues: [String] { CrossEncoderCandidatePick.allCases.map(\.rawValue) }

    /// The effort level, when set.
    public var effort: CrossEncoderEffort?
    /// The candidate pick, when set.
    public var candidatePick: CrossEncoderCandidatePick?

    /// Neither setting set.
    public static let unset = RecallSettings(effort: nil, candidatePick: nil)

    public init(effort: CrossEncoderEffort?, candidatePick: CrossEncoderCandidatePick?) {
        self.effort = effort
        self.candidatePick = candidatePick
    }

    /// The level the stage runs: the setting, else low.
    public var effectiveEffort: CrossEncoderEffort { effort ?? .low }
    /// The pick the stage uses: the setting, else score.
    public var effectivePick: CrossEncoderCandidatePick { candidatePick ?? .score }

    /// The effort level `text` names, or the typed refusal.
    public static func effort(named text: String) throws -> CrossEncoderEffort {
        guard let level = CrossEncoderEffort(rawValue: text) else { throw RecallSettingsError.unknownEffort(text) }
        return level
    }

    /// The candidate pick `text` names, or the typed refusal.
    public static func candidatePick(named text: String) throws -> CrossEncoderCandidatePick {
        guard let pick = CrossEncoderCandidatePick(rawValue: text) else {
            throw RecallSettingsError.unknownCandidatePick(text)
        }
        return pick
    }

    /// The settings the preferences rows hold; unset for an absent row.
    ///
    /// - Throws: `RecallSettingsError.unknownEffort` / `.unknownCandidatePick`
    ///   for a row whose text names nothing.
    public static func from(rows: [EstatePreferenceRow: String]) throws -> RecallSettings {
        var settings = RecallSettings.unset
        if let text = rows[.recallEffort] { settings.effort = try effort(named: text) }
        if let text = rows[.recallCandidatePick] { settings.candidatePick = try candidatePick(named: text) }
        return settings
    }

    /// The settings in `table`; unset when the table or a row is absent.
    ///
    /// - Throws: the refusal of `from(rows:)`, or the storage error.
    public static func read(from table: EstatePreferenceTable) async throws -> RecallSettings {
        try from(rows: try await table.values())
    }

    /// Write `effort` into `table` and return the settings read back. `now`
    /// stamps the row.
    ///
    /// - Throws: as `write(_:_:to:now:)`.
    public static func write(effort: CrossEncoderEffort, to table: EstatePreferenceTable, now: Date) async throws -> RecallSettings {
        try await write(.recallEffort, effort.rawValue, to: table, now: now)
    }

    /// Write `pick` into `table`, as `write(effort:to:now:)`.
    public static func write(candidatePick: CrossEncoderCandidatePick, to table: EstatePreferenceTable,
                             now: Date) async throws -> RecallSettings {
        try await write(.recallCandidatePick, candidatePick.rawValue, to: table, now: now)
    }

    /// The rows are read first with the new value in place: when the other
    /// row is refused, the write is refused and the table left unchanged, so
    /// a write never reports a refusal after it has stored something. A
    /// refused row is replaced by writing that row itself.
    ///
    /// - Throws: the refusal of `from(rows:)`, or the storage error.
    private static func write(_ row: EstatePreferenceRow, _ value: String, to table: EstatePreferenceTable,
                              now: Date) async throws -> RecallSettings {
        var rows = try await table.values()
        rows[row] = value
        _ = try from(rows: rows)
        try await table.set(row, to: value, now: now)
        return try await read(from: table)
    }

    /// The BM25 lane's list cap at `effort`: the level's cap (64, 128, 256,
    /// 512) or `frontierK` when that is deeper, so low is `frontierK`. The
    /// lexical read is 1000 deep outside tests (`SpanRerankStage.lexicalDepth`), so every cap
    /// is a cut of rows the read already ranked.
    public static func bm25ListCap(effort: CrossEncoderEffort, frontierK: Int) -> Int {
        let levelCap: Int
        switch effort {
        case .low: levelCap = 64
        case .medium: levelCap = 128
        case .high: levelCap = 256
        case .ultra: levelCap = 512
        }
        return max(frontierK, levelCap)
    }
}
