import Foundation
import LocusKit
import Testing
@testable import VaultKit

private struct Vectors<Case: Decodable>: Decodable {
    let source: String
    let cases: [Case]
}

private struct InboundCase: Decodable {
    let name: String
    let frontmatter: [String: String]
    let accepted: Bool
}

private struct DeltaCase: Decodable {
    let name: String
    let previous: [String: Int]
    let current: [String: Int]
    let changed: [String]
    let deleted: [String]
}

private struct StartupCase: Decodable {
    struct Row: Decodable {
        let state: String
        let content: String
        let tombstoned: Bool
    }
    let name: String
    let body: String
    let rows: [Row]
    let classification: String
}

private struct RestartStampCase: Decodable {
    struct Stamp: Decodable {
        let sha256: String
        let drawerID: String?
    }
    let name: String
    let stamp: Stamp?
    let manifestVersion: Int?
    let vaultText: String
    let believedRowID: String?
    let s35: String
    let bodyMatchesNoRow: Bool
    let expected: String
}

private struct InboundLineageCase: Decodable {
    let name: String
    let mootID: String
    let accepted: Bool
}

@Suite("Resident shared vectors")
struct ResidentVectorTests {
    private func vectors<T: Decodable>(_ name: String, as: T.Type) throws -> Vectors<T> {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("VaultKitTests/Fixtures/resident/\(name).json")
        return try JSONDecoder().decode(Vectors<T>.self, from: Data(contentsOf: url))
    }

    @Test func restartStampVectors() throws {
        for vector in try vectors("restart_stamp", as: RestartStampCase.self).cases {
            let stamp = vector.stamp.map { VaultExportManifestEntry(sha256: $0.sha256, drawerID: $0.drawerID) }
            let classification: VaultResidentService.StartupClassification =
                vector.s35 == "awaitExport" ? .awaitExport : .importNormally
            let result = ResidentRestartDecision.decide(
                stamp: stamp, manifestVersion: vector.manifestVersion, vaultText: vector.vaultText,
                believedRowID: vector.believedRowID, s35: classification, bodyMatchesNoRow: vector.bodyMatchesNoRow)
            let expected: ResidentRestartDecision
            switch vector.expected {
            case "conflict": expected = .conflict
            case "importNote": expected = .importNote
            case "awaitExport": expected = .awaitExport
            case "unchanged": expected = .unchanged
            case "importWithoutStamp": expected = .importWithoutStamp
            default: Issue.record("Unknown outcome: \(vector.expected)"); continue
            }
            #expect(result == expected, "\(vector.name)")
        }
    }

    @Test func inboundLineageVectors() throws {
        let explicitID = try #require(UUID(uuidString: "12345678-1234-1234-1234-123456789abc"))
        for vector in try vectors("inbound_lineage", as: InboundLineageCase.self).cases {
            let frontmatter = ["moot_id": vector.mootID]
            let note = NoteIR(stableSourceKey: "vectors/\(vector.name)", body: [Block(kind: "markdown", text: "body")],
                              frontmatter: frontmatter, mootID: UUID(uuidString: vector.mootID))
            let ids = ResidentInboundLineageIDs.ids(for: note)
            #expect(ids.contains(explicitID) == vector.accepted, "\(vector.name)")
            #expect(ids.contains(DrawerMapping.lineageID(forStableSourceKey: note.stableSourceKey)), "\(vector.name)")
        }
    }

    @Test func inboundScreenVectors() throws {
        for vector in try vectors("inbound_screen", as: InboundCase.self).cases {
            let note = NoteIR(stableSourceKey: "vectors/\(vector.name)", body: [Block(text: "body")],
                              frontmatter: vector.frontmatter)
            let survivors = ResidentInboundScreen.markedSurvivors([note])
            #expect((!survivors.isEmpty) == vector.accepted, "\(vector.name)")
            if vector.accepted {
                #expect(survivors == [note], "\(vector.name)")
            }
        }
    }

    @Test func snapshotDeltaVectors() throws {
        for vector in try vectors("snapshot_delta", as: DeltaCase.self).cases {
            let previous = vector.previous.mapValues { Date(timeIntervalSince1970: TimeInterval($0)) }
            let current = vector.current.mapValues { Date(timeIntervalSince1970: TimeInterval($0)) }
            let result = VaultSnapshotDelta.between(previous: previous, current: current)
            #expect(Set(result.changed) == Set(vector.changed), "\(vector.name): changed")
            #expect(Set(result.deleted) == Set(vector.deleted), "\(vector.name): deleted")
        }
    }

    @Test func startupClassificationVectors() throws {
        for vector in try vectors("startup_classification", as: StartupCase.self).cases {
            let lineage = UUID()
            let rows = vector.rows.enumerated().map { index, row in
                Drawer(id: "row-\(index)", content: row.content, parentNodeId: "room", addedBy: "test",
                       filedAt: Date(timeIntervalSince1970: 0), embeddingModelID: "test",
                       tombstonedAt: row.tombstoned ? Date(timeIntervalSince1970: 1) : nil,
                       adjectiveBitmap: Int64(row.state == "superseded" ? State.superseded.rawValue : State.active.rawValue),
                       lineageID: lineage)
            }
            let note = NoteIR(stableSourceKey: "vectors/\(vector.name)", body: [Block(text: vector.body)])
            let result = VaultResidentService.startupClassification(for: note, lineage: lineage, in: rows)
            switch result {
            case .importNormally:
                #expect(vector.classification == "importNormally", "\(vector.name)")
            case .awaitExport:
                #expect(vector.classification == "awaitExport", "\(vector.name)")
            }
        }
    }
}
