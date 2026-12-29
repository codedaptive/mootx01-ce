import PersistenceKitSchemaMigrations
import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteConfig
@testable import PersistenceKitSQLite
import SQLCipher

extension AuditRepairFixtures {


    static func buildHistoricalEstate(at url: URL) throws -> HistoricalRows {
        try copyHistoricalFixture("hist_swift", to: url)
        return HistoricalRows(
            zeroPacked: try #require(UUID(uuidString: "00000001-0000-4000-8000-000000000001")),
            physicalZero: try #require(UUID(uuidString: "00000001-0000-4000-8000-000000000004")),
            missedSecond: try #require(UUID(uuidString: "00000001-0000-4000-8000-000000000003")),
            missedFirst: try #require(UUID(uuidString: "00000001-0000-4000-8000-000000000002")),
            fullWidth: try #require(UUID(uuidString: "00000001-0000-4000-8000-000000000005")))
    }

    static func buildNullEstate(at url: URL, nullCase: NullCase) throws -> NullRows {
        let rows = NullRows(target: UUID(), zeroPacked: UUID(), physicalZero: UUID(), fullWidth: UUID())
        let handle = try openRawFixture(url)
        defer { sqlite3_close(handle) }
        try disableDQS(handle)
        try rawExec(handle, legacyAuditDDL(hlcNotNull: true))
        try addChronoColumns(handle, tail: "")
        try rawExec(handle, auditInsertSQL(row: rows.zeroPacked, packed: 0, split: [0, 0, 0]))
        try rawExec(handle, auditInsertSQL(row: rows.physicalZero, packed: packedPhysicalZero, split: [0, 2, 1]))
        try rawExec(handle, auditInsertSQL(row: rows.fullWidth, packed: packedFullWidth,
                                           split: [1_700_000_000_000_000, 7, 3]))
        try rawExec(handle, auditInsertSQL(row: rows.target, packed: nullCase.packed, split: nullCase.split))
        try rawExec(handle, rowChronoDDL)
        try rawExec(handle, chronoDDL)
        return rows
    }

    static func buildRefusalEstate(at url: URL, shape: RefusalShape) throws {
        try copyHistoricalFixture("sentinel_zero", to: url)
        let handle = try openRawFixture(url)
        defer { sqlite3_close(handle) }
        try rawExec(handle, auditInsertSQL(row: UUID(), packed: nil, split: shape.split))
    }

    static func buildNonIntegerPackedEstate(at url: URL, packedLiteral: String) throws -> NonIntegerRows {
        try copyHistoricalFixture("sentinel", to: url)
        let rows = NonIntegerRows(
            sentinel: try #require(UUID(uuidString: "00000003-0000-4000-8000-000000000001")),
            damaged: UUID())
        let handle = try openRawFixture(url)
        defer { sqlite3_close(handle) }
        try rawExec(handle, auditInsertSQL(row: rows.damaged, packedLiteral: packedLiteral, split: [5, 5, 5]))
        return rows
    }

    static func buildAuditViewEstate(at url: URL) throws {
        let handle = try openRawFixture(url)
        defer { sqlite3_close(handle) }
        try disableDQS(handle)
        try rawExec(handle, legacyAuditDDL(hlcNotNull: true))
        try addChronoColumns(handle, tail: " NOT NULL DEFAULT 0")
        try rawExec(handle, auditInsertSQL(row: UUID(), packed: packedFirst))
        try rawExec(handle, #"ALTER TABLE "_storagekit_audit" RENAME TO "_storagekit_audit_real""#)
        try rawExec(handle, #"CREATE VIEW "_storagekit_audit" AS SELECT * FROM "_storagekit_audit_real""#)
    }

    static func buildSingleStaleIndexEstate(at url: URL, stale: StaleIndex) throws {
        let variant: String
        switch stale {
        case .rowChrono: variant = "stale_row"
        case .chrono: variant = "stale_chrono"
        }
        try copyHistoricalFixture(variant, to: url)
    }

    static func buildHealthyRowsEstate(at url: URL, chronoIndexDDL: String?) throws {
        let handle = try openRawFixture(url)
        defer { sqlite3_close(handle) }
        try disableDQS(handle)
        try rawExec(handle, legacyAuditDDL(hlcNotNull: true))
        try addChronoColumns(handle, tail: " NOT NULL DEFAULT 0")
        try rawExec(handle, rowChronoDDL)
        if let chronoIndexDDL {
            try rawExec(handle, chronoIndexDDL)
        }
        try rawExec(handle, auditInsertSQL(row: UUID(), packed: 0, split: [0, 0, 0]))
        try rawExec(handle, auditInsertSQL(row: UUID(), packed: packedFullWidth,
                                           split: [1_700_000_000_000_000, 7, 3]))
    }

    static func buildRowOnlyDamageEstate(at url: URL) throws -> UUID {
        let damaged = UUID()
        let handle = try openRawFixture(url)
        defer { sqlite3_close(handle) }
        try disableDQS(handle)
        try rawExec(handle, legacyAuditDDL(hlcNotNull: true))
        try addChronoColumns(handle, tail: " NOT NULL DEFAULT 0")
        try rawExec(handle, rowChronoDDL)
        try rawExec(handle, chronoDDL)
        try rawExec(handle, auditInsertSQL(row: damaged, packed: packedFirst))
        try rawExec(handle, auditInsertSQL(row: UUID(), packed: 0, split: [0, 0, 0]))
        return damaged
    }
}
