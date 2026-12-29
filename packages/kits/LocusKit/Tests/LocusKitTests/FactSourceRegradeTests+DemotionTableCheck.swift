import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    // MARK: The demotion passes the table check (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts)

    @Test("the demotion moves the state along the lifecycle table's accepted → contested edge and runs the gate's check, keeping every other bit; a demoted row the check refuses throws")
    func demotionPassesTheTableCheck() throws {
        // An accepted row at canonical trust (raw 3), elevated (16), private,
        // with bits above the access fields set.
        let accepted = Int64(RowState.accepted.rawValue) | (16 << 6) | (3 << 18) | (1 << 40)
        let demoted = try FactSourceRegrade.demoted(accepted, operational: 1 << 17, provenance: 7)
        #expect(demoted & 63 == Int64(RowState.contested.rawValue))
        #expect(demoted & ~63 == accepted & ~63, "only the state moves")
        #expect(try RowStateAutomaton.validate(from: .accepted, on: .contest, targetingFields: BitmapFields(
            adjective: UInt64(bitPattern: demoted), operational: 1 << 17, provenance: 7)) == .contested)
        // Secret (48) and public (32): the edge is legal, the combination is
        // not, so the demotion refuses as the gate does.
        let secretPublic = Int64(RowState.accepted.rawValue) | (48 << 6) | (32 << 12) | (3 << 18)
        #expect(throws: RowStateError.self) {
            _ = try FactSourceRegrade.demoted(secretPublic, operational: 0, provenance: 0)
        }
    }

    @Test("every demotion event a tightening writes is a move the lifecycle table admits: accepted --contest--> contested on the event's own bitmaps",
          arguments: ["sensitivity", "trust", "exportability"])
    func demotionEventsPassTheTableCheck(_ axis: String) async throws {
        let f = try await fixture()
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.canonical), now: filedAt)
        if axis == "exportability" { try await f.estate.mutate(rowID: f.source.id, kind: .correctExportability(.public_), now: filedAt) }
        _ = try await addAccepted(f, Self.acceptedID)
        switch axis {
        case "sensitivity": try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.restricted), now: filedAt)
        case "trust": try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.derived), now: filedAt)
        default: try await f.estate.mutate(rowID: f.source.id, kind: .correctExportability(.private_), now: filedAt)
        }
        let demotion = try await demotionEvents(f.estate, Self.acceptedID)
        #expect(demotion.count == 1, "\(axis)")
        for event in demotion {
            let before = try #require(event.beforeBitmaps)
            #expect(RowState(rawValue: UInt8(before.adjective & 63)) == .accepted)
            let after = event.afterBitmaps
            #expect(try RowStateAutomaton.validate(from: .accepted, on: .contest, targetingFields: BitmapFields(
                adjective: UInt64(bitPattern: after.adjective), operational: UInt64(bitPattern: after.operational),
                provenance: UInt64(bitPattern: after.provenance))) == RowState(rawValue: UInt8(after.adjective & 63)),
                "\(axis): the written state is the table's next state")
        }
    }

    @Test("tightens: sensitivity rank rises, exportability leaves public, or trust raw rises; unknown raws resolve toward tightening")
    func tightensDirection() {
        let base: Int64 = (16 << 6) | (32 << 12) | (3 << 18)
        #expect(FactSourceRegrade.tightens(prior: base, after: (base & ~(63 << 6)) | (32 << 6)))
        #expect(!FactSourceRegrade.tightens(prior: base, after: base & ~(63 << 6)))
        #expect(FactSourceRegrade.tightens(prior: base, after: base & ~(63 << 12)))
        #expect(FactSourceRegrade.tightens(prior: base, after: (base & ~(63 << 18)) | (4 << 18)))
        #expect(!FactSourceRegrade.tightens(prior: base, after: (base & ~(63 << 18)) | (1 << 18)))
        #expect(!FactSourceRegrade.tightens(prior: base, after: base))
        #expect(FactSourceRegrade.tightens(prior: base, after: (base & ~(63 << 18)) | (40 << 18)), "an unknown trust raw ranks least trusted")
    }

    @Test("stricter reads trust as tightens does: the higher raw, an unknown raw above ambient kept, never rewritten lower")
    func stricterTrustOrderMatchesTightens() {
        // Trust bits 18-23; raw 40 is unknown and ranks least trusted.
        #expect(FactSourceRegrade.stricter(fact: 40 << 18, source: 3 << 18) >> 18 & 63 == 40)
        #expect(FactSourceRegrade.stricter(fact: 3 << 18, source: 40 << 18) >> 18 & 63 == 40)
        #expect(FactSourceRegrade.stricter(fact: 3 << 18, source: 1 << 18) >> 18 & 63 == 3)
        #expect(!FactSourceRegrade.tightens(prior: 40 << 18, after: FactSourceRegrade.stricter(fact: 40 << 18, source: 6 << 18)))
    }
}
