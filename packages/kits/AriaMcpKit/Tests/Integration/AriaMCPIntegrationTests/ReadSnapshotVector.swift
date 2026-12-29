// ReadSnapshotVector.swift: the shared read-snapshot byte vector (Tests/Conformance/aria_read_snapshot_bytes.json),
// loaded relative to this file.

import Foundation

struct ReadSnapshotVector: Decodable {
    struct Admin: Decodable {
        let estateName: String
        let estateUUIDPlaceholder: String
        let body: String
    }
    struct Lattice: Decodable {
        let udcCodes: [String]
        let body: String
    }
    let adminEstates: Admin
    let lattice: Lattice

    static func load() throws -> Self {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../../Conformance/aria_read_snapshot_bytes.json")
            .standardizedFileURL
        return try JSONDecoder().decode(Self.self, from: Data(contentsOf: url))
    }
}
