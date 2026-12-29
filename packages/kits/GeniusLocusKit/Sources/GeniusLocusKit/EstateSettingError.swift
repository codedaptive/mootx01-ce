// EstateSettingError.swift — GeniusLocusKit
//
// A refused estate setting (the table: EstatePreferenceTable.swift).

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - Estate settings

/// A refused estate setting write.
public enum EstateSettingError: Error, Equatable, Sendable, CustomStringConvertible {
    /// The key is not in `EstateSettingKeys`; nothing was written.
    case notASetting(String)
    /// The key is `feature_preference.fact-extraction`, which the table's
    /// setters refuse: its `enabled` is changed only through
    /// `setFactExtractionEnabled`; nothing was written.
    case writtenOnlyBySetter(String)

    public var description: String {
        switch self {
        case .notASetting(let key): return "'\(key)' is not an estate setting"
        case .writtenOnlyBySetter(let key): return "'\(key)' is set only through setFactExtractionEnabled"
        }
    }
}
