#if GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG

import Foundation
import GeniusLocusKit

public enum FlatLayoutMigration {

    public enum Outcome: Sendable, Equatable {
        case nothingToMove
        case moved(files: [String])
        case refused(flat: URL, catalog: URL)
        /// A key held for the destination database path that relocation may not replace:
        /// it differs from the old path's key, cannot be read, or belongs to a database
        /// already at the destination. No key, directory or file was touched.
        case refusedKeyConflict(destination: URL)
    }
}

#endif
