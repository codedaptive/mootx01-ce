// TheoremsTests+Provenance.swift
//
// TheoremsTests: the Theorem 8 (first-class memory provenance) demonstration
// (suite declared in TheoremsTests.swift).

import Testing
import SubstrateTypes
import Foundation
@testable import GeniusLocusKit

extension TheoremsTests {

    // MARK: - Theorem 8: First-class memory provenance

    /// The provenance bitmap bit that distinguishes user-confirmed
    /// content from unconfirmed observations. The substrate has no
    /// reserved bit for "confirmed"; this fixture allocates bit 0 of a
    /// row's `provenance.bits` bitmap value for the demonstration. A
    /// production deployment would document the assignment in the
    /// bitmap-patterns skill; for the conformance fixture the bit is
    /// scoped to this test file.
    private static let confirmedBit: UInt64 = 0x1

    /// Demonstrates that a query filter over the confirmed bit selects
    /// exactly the user-confirmed rows. The dataset matches the
    /// implementation plan's setup: 10 unconfirmed observations and 10
    /// user-confirmed directives. The "actor acts on the confirmed set"
    /// is restated here as "the projection filtered by the confirmed
    /// bit returns exactly the 10 confirmed rows."
    @Test
    func theorem8_ProvenanceConfirmedBitSelectsExactlyConfirmedRows() {
        var log = UnifiedAuditLog()
        var confirmedRows: Set<UUID> = []
        var unconfirmedRows: Set<UUID> = []

        // Ten unconfirmed observations — provenance bitmap has the
        // confirmed bit clear.
        for i in 0..<10 {
            let row = UUID()
            unconfirmedRows.insert(row)
            log.add(entry(hlcStep: Int64(i + 1),
                          verb: .capture,
                          row: row,
                          fieldPath: "provenance.bits",
                          after: .bitmap(0)))
        }
        // Ten user-confirmed directives — provenance bitmap has the
        // confirmed bit set. Mutate after capture so the audit trail
        // reflects "captured, then confirmed" rather than a one-shot
        // capture with confirmation already baked in.
        for i in 0..<10 {
            let row = UUID()
            confirmedRows.insert(row)
            log.add(entry(hlcStep: Int64(100 + i * 2),
                          verb: .capture,
                          row: row,
                          fieldPath: "provenance.bits",
                          after: .bitmap(0)))
            log.add(entry(hlcStep: Int64(100 + i * 2 + 1),
                          verb: .mutate,
                          row: row,
                          fieldPath: "provenance.bits",
                          after: .bitmap(Self.confirmedBit)))
        }

        let projection = AuditProjectionFold.project(log)
        #expect(projection.liveRows.count == 20)

        // Filter by the confirmed bit at the projection layer. This is
        // the substrate-level statement of the implementation plan's
        // "agent issues actions; verify actions taken only on confirmed
        // directives" criterion.
        let confirmedHits = projection.liveRows.filter { row in
            guard case .bitmap(let bits) = row.fields["provenance.bits"]
            else { return false }
            return (bits & Self.confirmedBit) != 0
        }
        #expect(confirmedHits.count == 10,
                "exactly the ten confirmed rows match the bitmap predicate")
        #expect(Set(confirmedHits.map(\.rowID)) == confirmedRows)

        let unconfirmedHits = projection.liveRows.filter { row in
            guard case .bitmap(let bits) = row.fields["provenance.bits"]
            else { return true }
            return (bits & Self.confirmedBit) == 0
        }
        #expect(unconfirmedHits.count == 10,
                "exactly the ten unconfirmed rows match the inverse predicate")
        #expect(Set(unconfirmedHits.map(\.rowID)) == unconfirmedRows)
    }
}
