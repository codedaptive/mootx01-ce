import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing

// Shared setup for the CanonicalPayloadConvergenceTests suite: the shared conformance vector,
// the SQLite storage and scratch path, the legacy-row seed and the payload reader.

extension CanonicalPayloadConvergenceTests {
    struct Vector: Decodable {
        struct Case: Decodable {
            let name: String
            let payload: String
            let legacyRust: String
        }
        let cases: [Case]
    }

    static func vector() throws -> Vector {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("LocusKit/Tests/Conformance/canonical_payload_v1.json")
        return try JSONDecoder().decode(Vector.self, from: Data(contentsOf: url))
    }

    func storage(_ url: URL) throws -> SQLiteStorage {
        try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5)))
    }

    func temporaryURL() -> URL {
        TestScratch.directory.appendingPathComponent("canonical-payload-convergence-\(UUID()).sqlite")
    }

    /// A row exactly as an earlier build left it: the payload bytes and the
    /// identity columns that build wrote beside them.
    func seed(_ storage: any Storage, factID: String, payload: String) async throws {
        let json = (try? JSONSerialization.jsonObject(with: Data(payload.utf8)) as? [String: Any]) ?? [:]
        func text(_ snake: String, _ camel: String) -> String { (json[snake] ?? json[camel]) as? String ?? "x" }
        let version = (json["payload_version"] ?? json["payloadVersion"]) as? Int ?? 1
        let precision = (json["temporal_precision"] ?? json["temporalPrecision"]) as? String
        _ = try await storage.rowStore.upsert(table: "kg_fact_canonical_values", values: [
            "fact_id": .text(factID), "catalog_id": .text(text("catalog_id", "catalogID")),
            "shape_id": .text(text("shape_id", "shapeID")), "value_type": .text(text("value_type", "valueType")),
            "normalized_value": .text(text("normalized_value", "normalizedValue")),
            "temporal_precision": precision.map(TypedValue.text) ?? .null,
            "payload_version": .int(Int64(version)), "canonical_payload": .json(Data(payload.utf8))
        ], conflictColumns: ["fact_id"])
    }

    func payloads(_ storage: any Storage) async throws -> [String: String] {
        var result: [String: String] = [:]
        for row in try await storage.rowStore.query(table: "kg_fact_canonical_values", where: nil, orderBy: [],
                                                    limit: nil, offset: nil) {
            guard case .text(let id)? = row["fact_id"] else { continue }
            switch row["canonical_payload"] {
            case .json(let bytes)?, .blob(let bytes)?: result[id] = String(decoding: bytes, as: UTF8.self)
            default: Issue.record("no payload for \(id)")
            }
        }
        return result
    }
}
