// RecallSettingsError.swift — GeniusLocusKit
//
// The refusals of the recall settings (RecallSettings.swift).
//
import CorpusKit
import Foundation

/// A refused recall setting.
public enum RecallSettingsError: Error, Equatable, Sendable, CustomStringConvertible {
    /// A value that names no effort level.
    case unknownEffort(String)
    /// A value that names no candidate pick.
    case unknownCandidatePick(String)
    /// No estate was installed on the kit, so a value could not be persisted.
    case notPersisted

    public var description: String {
        switch self {
        case .unknownEffort:
            return "recall.effort must be \(CrossEncoderEffort.spelledList)"
        case .unknownCandidatePick:
            return "recall.candidate_pick must be \(CrossEncoderCandidatePick.spelledList)"
        case .notPersisted: return "recall settings have no estate in this server"
        }
    }
}
