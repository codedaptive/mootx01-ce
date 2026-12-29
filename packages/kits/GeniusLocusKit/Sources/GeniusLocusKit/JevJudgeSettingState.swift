// JevJudgeSettingState.swift — GeniusLocusKit
//
// The Jev judge setting as read (the table: EstatePreferenceTable.swift).

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - The Jev judge setting

/// What a read of the Jev judge setting shows: the switch in force, where it
/// came from, and whether a key is set. Never the key.
public struct JevJudgeSettingState: Equatable, Sendable {
    /// `on` or `off`: the switch in force (unset, or a stored value that names
    /// nothing, is off).
    public let judge: String
    /// `setting` (the row holds on or off), `default` (no row) or `refused`
    /// (the row names nothing; the judge stays off).
    public let origin: String
    /// Whether a key row is set.
    public let keySet: Bool

    /// The one line the command prints: `jev_judge <on|off> (<origin>); key <set|not set>`.
    public var line: String { "jev_judge \(judge) (\(origin)); key \(keySet ? "set" : "not set")" }
}
