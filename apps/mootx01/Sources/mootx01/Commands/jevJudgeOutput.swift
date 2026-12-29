// jevJudgeOutput.swift
//
// jevJudgeOutput: the line `mootx01 jev-judge` prints, after applying a named change.

import ArgumentParser
import Foundation
import GeniusLocusKit

/// Apply a change (when one is named) to `table` and return the line the
/// command prints; `allowPlaintextKey` is the opt-in for a key on an estate
/// that stores in clear. Shared by the command and the tests.
func jevJudgeOutput(judge: String?, key: String?, clearKey: Bool, allowPlaintextKey: Bool,
                    table: EstatePreferenceTable, now: Date) async throws -> String {
    if judge == nil, key == nil, !clearKey { return try await table.jevJudgeState().line }
    return try await table.setJevJudge(judge: judge, key: key, clearKey: clearKey, allowPlaintextKey: allowPlaintextKey,
                                       now: now).line
}
