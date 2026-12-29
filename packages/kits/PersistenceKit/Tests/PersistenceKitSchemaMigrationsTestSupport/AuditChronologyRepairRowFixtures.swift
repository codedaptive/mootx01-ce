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

    struct HistoricalRows: Sendable {
        let zeroPacked: UUID
        let physicalZero: UUID
        let missedSecond: UUID
        let missedFirst: UUID
        let fullWidth: UUID
    }

    struct NullRows: Sendable {
        let target: UUID
        let zeroPacked: UUID
        let physicalZero: UUID
        let fullWidth: UUID
    }

    struct NonIntegerRows: Sendable {
        let sentinel: UUID
        let damaged: UUID
    }

    struct WriteProbe: Equatable, Sendable, CustomStringConvertible {
        let totalChanges: Int64
        let dataVersion: Int64
        let schemaVersion: Int64

        var description: String {
            "total_changes=\(totalChanges) data_version=\(dataVersion) schema_version=\(schemaVersion)"
        }
    }
}
