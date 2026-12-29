#if GLK_MIGRATION_V1_0_TO_V1_1

import Testing
import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SynapseKit
import EngramLib
import SubstrateTypes
@testable import GeniusLocusKitSchemaMigrations
import SQLCipher
@testable import GeniusLocusKit

// Shared setup for the SharedContentRebuildResumeTests suite: the training-order list.

extension SharedContentRebuildResumeTests {
    /// A training order that is neither id order nor its reverse, with ids in
    /// both cases, as a store holding Swift and Rust rows has them.
    static let trainingOrder = [
        "c3000000-0000-4000-8000-000000000001",
        "1a000000-0000-4000-8000-000000000002",
        "F7000000-0000-4000-8000-000000000003",
        "05000000-0000-4000-8000-000000000004",
        "a9000000-0000-4000-8000-000000000005",
        "3E000000-0000-4000-8000-000000000006",
    ]
}

#endif
