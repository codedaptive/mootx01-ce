// recallSettingOutput.swift
//
// recallSettingOutput: set a recall setting (when a value is given) and return what the command prints.

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootEstateOpen

/// Set `value` (when given) in `table` and return what the command prints, or
/// the refusal text. `now` stamps a written row. Shared by both commands and
/// the tests.
func recallSettingOutput(_ kind: RecallSettingKind, value: String?, table: EstatePreferenceTable, now: Date) async throws -> String {
    let settings: RecallSettings
    switch (kind, value) {
    case (.effort, let value?): settings = try await RecallSettings.write(effort: try RecallSettings.effort(named: value), to: table, now: now)
    case (.candidatePick, let value?):
        settings = try await RecallSettings.write(candidatePick: try RecallSettings.candidatePick(named: value), to: table, now: now)
    case (_, nil): settings = try await RecallSettings.read(from: table)
    }
    let (key, shown, set): (String, String, Bool)
    switch kind {
    case .effort: (key, shown, set) = ("recall_effort", settings.effectiveEffort.rawValue, settings.effort != nil)
    case .candidatePick: (key, shown, set) = ("candidate_pick", settings.effectivePick.rawValue, settings.candidatePick != nil)
    }
    if value != nil { return "\(key) \(shown)" }
    return set ? shown : "\(shown) (default)"
}
