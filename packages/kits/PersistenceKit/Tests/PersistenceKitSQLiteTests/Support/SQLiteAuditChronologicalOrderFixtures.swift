// SQLiteAuditChronologicalOrderFixtures.swift
// SQLiteAuditChronologicalOrderTests setup: the storage and the audit event builder.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

extension SQLiteAuditChronologicalOrderTests {

    func makeStorage() throws -> (SQLiteStorage, URL) {
        let dbURL = PersistenceScratchDirectory.url("chrono.sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dbURL, busyTimeout: 5.0)
        ))
        return (storage, dbURL)
    }

    func makeEvent(rowID: UUID, hlc: HLC, verb: String) -> AuditEvent {
        AuditEvent(
            estateUuid: UUID(),
            rowId: rowID,
            hlc: hlc,
            verb: verb,
            beforeBitmaps: nil,
            afterBitmaps: (1, 2, 3),
            beforeLatticeAnchor: nil,
            afterLatticeAnchor: LatticeAnchor(udcCode: 0),
            actor: "chrono-test"
        )
    }
}
