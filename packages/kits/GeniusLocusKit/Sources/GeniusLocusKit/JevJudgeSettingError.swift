// JevJudgeSettingError.swift — GeniusLocusKit
//
// A refused Jev judge setting (the table: EstatePreferenceTable.swift).

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - The Jev judge setting

/// A refused Jev judge setting change. No case carries the key.
public enum JevJudgeSettingError: Error, Equatable, Sendable, CustomStringConvertible {
    /// A switch value other than `on` or `off`.
    case unknownSwitch
    /// A key that is empty or only whitespace.
    case emptyKey
    /// A key holding a character outside visible ASCII (it goes into an HTTP
    /// header).
    case invalidKey
    /// A key and a clear in one change.
    case keyAndClear
    /// A change that names nothing.
    case nothingToChange
    /// A key for an estate that would store it readable on disk, without the
    /// opt-in (ruling J4 B).
    case plaintextKeyRefused
    /// A Jev row through a generic setter: only `setJevJudge` writes them.
    case jevRowNeedsJevSetter

    public var description: String {
        switch self {
        case .unknownSwitch: return "fact_judge_jev.switch must be on or off"
        case .emptyKey: return "the Jev key is empty"
        case .invalidKey: return "the Jev key must be visible ASCII characters, with no spaces"
        case .keyAndClear: return "set a Jev key or clear it, not both"
        case .nothingToChange: return "name the switch, a key or a key clear"
        case .plaintextKeyRefused:
            return "this estate stores its preferences in clear (a plaintext estate, or PostgreSQL without row encryption), so the Jev key would be readable on disk; pass --allow-plaintext-key to store it anyway"
        case .jevRowNeedsJevSetter: return "the Jev judge rows are written only through the Jev judge setting"
        }
    }
}
