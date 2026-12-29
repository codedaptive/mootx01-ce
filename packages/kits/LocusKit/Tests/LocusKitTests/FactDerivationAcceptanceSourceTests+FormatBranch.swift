// FactDerivationAcceptanceSourceTests+FormatBranch.swift

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

/// Answers the format question the way GLK would from an `AcceptanceFormatCase`: no
/// ledger is false, a ledger without its row throws, else the version is 1.11 or later.
private struct FixtureFormatSource: FactDerivationAcceptanceSource {
    let format: AcceptanceFormatCase

    func carriesBindingProtocolByEstateFormat() async throws -> Bool {
        guard format.ledger > 0 else { return false }
        guard let row = format.row else { throw SeamUnavailable() }
        return row.major > 1 || (row.major == 1 && row.minor >= 11)
    }
    func acceptancePointer(workKeyDigest: String) async throws -> FactDerivationAcceptancePointer? { nil }
}

extension FactDerivationAcceptanceSourceTests {
    /// The fixture declaration of GLK's estate-format table.
    private static let formatSchema = SchemaDeclaration(kitID: GLKOwned.formatKit, version: 1, tables: [
        TableDeclaration(name: GLKOwned.formatTable, columns: [.text("id"), .int("major"), .int("minor")],
                         primaryKey: ["id"]),
    ], indices: [])

    // MARK: - 1. The format branch

    @Test("the seam's format branch gives the old read's answer without reading GLK's ledger or table",
          arguments: [
              AcceptanceFormatCase(ledger: 0, row: nil),
              AcceptanceFormatCase(ledger: 1, row: (1, 10)),
              AcceptanceFormatCase(ledger: 1, row: (1, 11)),
              AcceptanceFormatCase(ledger: 1, row: (2, 0)),
              AcceptanceFormatCase(ledger: 1, row: nil),
          ])
    func formatBranchAgreesWithTheOldRead(_ format: AcceptanceFormatCase) async throws {
        let inner = TestStorage.sqlite(TestStorage.tempURL())
        try await inner.open(schema: Self.unrelatedSchema)
        if format.ledger > 0 {
            try await inner.open(schema: Self.formatSchema)
            if let row = format.row {
                _ = try await inner.rowStore.insert(table: GLKOwned.formatTable, values: [
                    "id": .text("estate-format"), "major": .int(row.major), "minor": .int(row.minor),
                ])
            }
        }
        let tripwire = TripwireStorage(base: inner)
        tripwire.log.arm()

        // A thrown error reads as nil, so "both throw" compares equal.
        let old = try? await FactDerivationBindingStore.hasProtocolSchema(storage: inner)
        let seam = try? await FactDerivationBindingStore.hasProtocolSchema(
            storage: tripwire, acceptanceSource: FixtureFormatSource(format: format))
        #expect(seam == old, "\(format): seam \(String(describing: seam)), old \(String(describing: old)) (nil = threw)")
        #expect(tripwire.log.reads.isEmpty, "\(format): GLK reads on the seam call \(tripwire.log.reads)")
    }
}
