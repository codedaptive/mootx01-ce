import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import PersistenceKitInMemory
import PersistenceKitTestSupport

extension ForeignWriteGateTests {

    enum DDLCall: String, CaseIterable, Sendable {
        case open, migrate, renameSchemaKit, createDataset, dropDataset, mergeShard
    }

    static let ddlCases: [(GateBackend, DDLCall)] = GateBackend.allCases.flatMap { backend in
        DDLCall.allCases.compactMap { call in
            backend == .inMemory && call == .mergeShard ? nil : (backend, call)
        }
    }
}
