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

    struct TimestampVector: Sendable, CustomTestStringConvertible {
        let nowMilliseconds: Int64
        let stamp: String

        var testDescription: String { stamp }

        static let all: [TimestampVector] = [
            TimestampVector(nowMilliseconds: 1_700_000_000_123, stamp: "2023-11-14T22:13:20.123Z"),
            TimestampVector(nowMilliseconds: -1, stamp: "1969-12-31T23:59:59.999Z"),
        ]
    }

    enum EpochGateEstate: Sendable {
        case damaged
        case healthy
    }

    struct EpochGateCase: Sendable, CustomTestStringConvertible {
        let name: String
        let estate: EpochGateEstate
        let now: Date

        var testDescription: String { name }

        static let all: [EpochGateCase] = [
            EpochGateCase(name: "damaged estate, exact epoch", estate: .damaged,
                          now: ISO8601.date(epochMilliseconds: 0)),
            EpochGateCase(name: "damaged estate, submillisecond epoch", estate: .damaged,
                          now: Date(timeIntervalSince1970: 0.0001)),
            EpochGateCase(name: "healthy estate, exact epoch", estate: .healthy,
                          now: ISO8601.date(epochMilliseconds: 0)),
            EpochGateCase(name: "healthy estate, submillisecond epoch", estate: .healthy,
                          now: Date(timeIntervalSince1970: 0.0001)),
        ]
    }

    struct AbortSite: Sendable, CustomTestStringConvertible {
        let table: String
        let message: String

        var testDescription: String { table }

        static let all: [AbortSite] = [
            AbortSite(table: "_storagekit_audit", message: "pk-push1 forced audit abort"),
            AbortSite(table: "_storagekit_migrations", message: "pk-push1 forced ledger abort"),
        ]
    }

    struct PushOuterRollback: Error {}
}
