// FactQualityLevelError.swift — GeniusLocusKit
//
// A refused fact quality level (the table: EstatePreferenceTable.swift).

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - The per-kind quality levels

/// A refused quality level read or change.
public enum FactQualityLevelError: Error, Equatable, Sendable, CustomStringConvertible {
    /// A kind outside `FactQualityLevelSetting.kinds`.
    case unknownKind(String)
    /// A level outside `FactQualityLevelSetting.levels` (the kind, the text).
    case invalidLevel(kind: String, value: String)

    public var description: String {
        switch self {
        case .unknownKind(let kind): return "unknown fact kind '\(kind)'"
        case .invalidLevel(let kind, let value):
            return "invalid level '\(value)' for fact kind '\(kind)'; allowed: "
                + FactQualityLevelSetting.levels.map(String.init).joined(separator: ", ")
        }
    }
}
