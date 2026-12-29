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

// SharedContentRebuildResumeTests: the drawerIndexRebuilt resume rule over a training-order list.
// The list is in SharedContentRebuildResumeTestsSupport.swift.

/// The `drawerIndexRebuilt` resume rule. The step walks the content ids in
/// training order (filedAt, content bytes, then id with ASCII case folded),
/// not id order, and checkpoints the last id of each committed batch. A
/// resume must start right after that id in the same list. Twin of the Rust
/// `rebuild_resume_tests` in rust/schema-migrations/src/shared_content_migration.rs:
/// the same fixture and the same expectations.
@Suite("SharedContentRebuildResume", .scratchDirectory)
struct SharedContentRebuildResumeTests {
    @Test("interrupted after every k rows, the resumed run covers the list exactly once")
    func resumeCoversListExactlyOnce() throws {
        let ids = Self.trainingOrder
        for k in 1...ids.count {
            // The run committed ids[0..<k] and checkpointed ids[k-1].
            var processed = Array(ids[0..<k])
            let resumeFrom = try #require(sharedContentRebuildResumeIndex(ids: ids, cursor: ids[k - 1]))
            processed += ids[resumeFrom...]
            #expect(processed == ids, "interrupted after \(k) rows")
        }
    }

    @Test("no cursor starts at the beginning")
    func noCursorStartsAtZero() throws {
        #expect(sharedContentRebuildResumeIndex(ids: Self.trainingOrder, cursor: nil) == 0)
    }

    @Test("a cursor missing from the list has no position, so the step rewalks the list")
    func missingCursorHasNoPosition() {
        let absent = "dd000000-0000-4000-8000-000000000009"
        // The same id in the other case is a different stored id: refused too.
        let otherCase = "C3000000-0000-4000-8000-000000000001"
        for (ids, cursor) in [(Self.trainingOrder, absent), (Self.trainingOrder, otherCase), ([], absent)] {
            #expect(sharedContentRebuildResumeIndex(ids: ids, cursor: cursor) == nil)
        }
    }
}

#endif
