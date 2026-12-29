// QueueKitSchemaTests.swift
//
// The queue table's declaration (QueueKitSchema.swift), in the PersistenceKit backend suite.

import Testing
import Foundation
import PersistenceKit
@testable import QueueKit

extension PersistenceKitBackendTests {

    @Test func tableNotAppendOnly() {
        // appendOnly MUST be false: the lifecycle updates rows in place.
        let decl = QueueKitSchema.declaration()
        let table = decl.tables.first { $0.name == queueKitTableName }!
        #expect(!table.appendOnly,
            "jobs table must be mutable, not appendOnly")
    }

    @Test func requiredIndices() {
        let decl = QueueKitSchema.declaration()
        let names = Set(decl.indices.map { $0.name })
        #expect(names.contains("idx_queuekit_status"))
        #expect(names.contains("idx_queuekit_claim_order"))
        #expect(names.contains("idx_queuekit_stream"))
    }
}
