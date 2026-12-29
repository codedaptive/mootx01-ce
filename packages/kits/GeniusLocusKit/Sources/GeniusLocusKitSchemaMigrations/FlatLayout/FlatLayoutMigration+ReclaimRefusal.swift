#if GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG

import Foundation
import GeniusLocusKit

extension FlatLayoutMigration {


    public enum ReclaimRefusal: Sendable, Equatable, CustomStringConvertible {
        case userContent(String)
        case unreadable(String)

        public var description: String {
            switch self {
            case .userContent(let what): return "the catalog estate holds \(what)"
            case .unreadable(let detail): return "the catalog estate could not be read: \(detail)"
            }
        }
    }
}

#endif
