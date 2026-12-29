import Foundation
import Testing
@testable import MootManager

@Suite struct TopologyEstatesPayloadTests {
    private static func entry(_ id: String, _ name: String) -> EstateAdminEntry {
        EstateAdminEntry(estateUUID: id, estateName: name, kind: "GLK", backend: "SQLite", mountState: "mounted")
    }

    private static let counted = TopologySnapshotCounts(
        drawerCount: 3, wingCount: 2, roomCount: 5, communityCount: 2,
        edgeCounts: TopologyEdgeCounts(tunnel: 2, kgFact: 1, lattice: 1), generatedTs: "2026-07-09T00:00:00Z")

    struct Row: Sendable, CustomTestStringConvertible {
        let name: String
        let hosted: [(entry: EstateAdminEntry, counts: TopologySnapshotCounts?)]
        let json: String
        var testDescription: String { name }
    }

    @Test(arguments: [
        Row(name: "empty", hosted: [], json: #"{"estates":[],"wireShape":"topology-v4"}"#),
        Row(name: "counted then pending",
            hosted: [(entry("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa", "Home"), counted),
                     (entry("BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB", "Work"), nil)],
            json: #"{"estates":[{"communityCount":2,"drawerCount":3,"edgeCounts":{"kgFact":1,"lattice":1,"tunnel":2},"#
                + #""generatedTs":"2026-07-09T00:00:00Z","id":"aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa","label":"Home","#
                + #""primary":true,"roomCount":5,"structurePending":false,"wingCount":2},"#
                + #"{"id":"BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB","label":"Work","primary":false,"structurePending":true}],"#
                + #""wireShape":"topology-v4"}"#),
        Row(name: "pending first, counts without generatedTs second",
            hosted: [(entry("e-1", "One"), nil),
                     (entry("e-2", "Two"), TopologySnapshotCounts(drawerCount: 0, wingCount: 0, roomCount: 0, communityCount: 0,
                        edgeCounts: TopologyEdgeCounts(tunnel: 0, kgFact: 0, lattice: 0), generatedTs: nil))],
            json: #"{"estates":[{"id":"e-1","label":"One","primary":true,"structurePending":true},"#
                + #"{"communityCount":0,"drawerCount":0,"edgeCounts":{"kgFact":0,"lattice":0,"tunnel":0},"#
                + #""id":"e-2","label":"Two","primary":false,"roomCount":0,"structurePending":false,"wingCount":0}],"#
                + #""wireShape":"topology-v4"}"#),
    ])
    func encode(row: Row) throws {
        let data = try APIJSON.encode(TopologyEstatesPayload(hosted: row.hosted))
        #expect(String(decoding: data, as: UTF8.self) == row.json)
    }
}
