// EstatePreferenceTable+setJevJudge.swift — GeniusLocusKit
//
// The Jev judge setting's read and its audited write (the table: EstatePreferenceTable.swift).
//
// Writes go through the plain row store. The recall and fact settings raise no
// audit event. The two Jev rows are written only by `setJevJudge`, which
// appends one audit event per row written, in the same transaction (ruling
// J3 B): it names the row and the action (`on`, `off`, `set`, `cleared`) and
// never the value, so the key never reaches the audit log. The generic setters
// refuse the Jev rows, so nothing else can write them unaudited.
//
// A key is stored only where the estate seals it (full database or row
// encryption), unless the caller opts in (ruling J4 B): on a plaintext estate,
// and on PostgreSQL without row encryption, `setJevJudge` refuses a key without
// `allowPlaintextKey` (the CLI's `--allow-plaintext-key`).

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - The Jev judge setting

public extension EstatePreferenceTable {
    /// The Jev judge setting in this estate. Reads whether the key row is set,
    /// never returns its value.
    func jevJudgeState() async throws -> JevJudgeSettingState {
        let rows = try await values()
        let keySet = rows[.jevJudgeKey].map { !$0.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty } ?? false
        switch rows[.jevJudgeSwitch] {
        case nil: return JevJudgeSettingState(judge: "off", origin: "default", keySet: keySet)
        case "on": return JevJudgeSettingState(judge: "on", origin: "setting", keySet: keySet)
        case "off": return JevJudgeSettingState(judge: "off", origin: "setting", keySet: keySet)
        default: return JevJudgeSettingState(judge: "off", origin: "refused", keySet: keySet)
        }
    }

    /// Change the Jev judge setting: the switch (`on` / `off`) when given, the
    /// key when given (trimmed), the key row removed when `clearKey`. Every
    /// argument is checked before anything is written: a key is refused where
    /// the table stores in clear (`storesInClear`) unless `allowPlaintextKey`.
    /// The writes share one timestamp `now` and one transaction with their
    /// audit events (one per row written, value never named). Returns the
    /// setting read back.
    ///
    /// - Throws: `JevJudgeSettingError` (nothing written), or the storage error.
    func setJevJudge(judge: String?, key: String?, clearKey: Bool, allowPlaintextKey: Bool,
                     now: Date) async throws -> JevJudgeSettingState {
        guard judge != nil || key != nil || clearKey else { throw JevJudgeSettingError.nothingToChange }
        guard !(key != nil && clearKey) else { throw JevJudgeSettingError.keyAndClear }
        if let judge, judge != "on", judge != "off" { throw JevJudgeSettingError.unknownSwitch }
        let trimmedKey = key?.trimmingCharacters(in: .whitespacesAndNewlines)
        if let trimmedKey, trimmedKey.isEmpty { throw JevJudgeSettingError.emptyKey }
        if let trimmedKey, !trimmedKey.utf8.allSatisfy({ (0x21...0x7e).contains($0) }) { throw JevJudgeSettingError.invalidKey }
        if trimmedKey != nil, storesInClear, !allowPlaintextKey { throw JevJudgeSettingError.plaintextKeyRefused }
        var rows: [(EstatePreferenceRow, String, action: String)] = []
        if let judge { rows.append((.jevJudgeSwitch, judge, action: judge)) }
        if let trimmedKey { rows.append((.jevJudgeKey, trimmedKey, action: "set")) }
        try await writeJev(rows, clearKey: clearKey, now: now)
        return try await jevJudgeState()
    }
}
