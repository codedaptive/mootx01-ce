// ConformanceRunner+Vector.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    // MARK: - Vector accommodation schema

    /// Schema that mirrors how SynapseKit stores embeddings on a backend: a
    /// keyed row carrying an opaque binary vector payload (`payload_binary`,
    /// e.g. a 32-byte packed Engram/fingerprint) and a float32 payload
    /// (`payload_float32`, e.g. a 384-d MiniLM embedding serialized to bytes).
    /// PersistenceKit owns no vector engine — these are plain BLOB columns.
    /// The fixtures below assert the ACCOMMODATION contract: every
    /// backend round-trips, bulk-hydrates, counts, and deletes vector-payload
    /// rows through the general RowStore surface.
    static let vectorAccommodationSchema = SchemaDeclaration(
        kitID: "ConformanceVectorAccommodationKit",
        version: 1,
        tables: [
            TableDeclaration(
                name: "vector_rows",
                columns: [
                    .uuid("id"),
                    .blob("payload_binary"),
                    .blob("payload_float32"),
                    .text("model_id"),
                    .int("dim")
                ],
                primaryKey: ["id"]
            )
        ]
    )

    // MARK: - Vector accommodation fixtures

    /// The vector-storage accommodation guarantee (SynapseKit-owned vector search / PERSISTENCEKIT_SPEC
    /// "Vector accommodation contract"). PersistenceKit does NOT own a k-NN
    /// engine; dense-embedding search lives in SynapseKit. What every backend
    /// MUST guarantee is that it accommodates a vector workload's STORAGE needs:
    ///   1. vector-payload row round-trip — a 32-byte binary payload and a
    ///      384-d float32 payload survive insert→query byte-for-byte;
    ///   2. bulk hydration at scale — ≥1k vector rows load back fully;
    ///   3. count and delete over those rows.
    /// All exercised through RowStore/BlobStore, no vector-specific surface.
    func vectorFixtures() async throws {
        let storage = try await factory()
        try await storage.open(schema: Self.vectorAccommodationSchema)
        defer { Task { await storage.close() } }

        // (1) Vector-payload row round-trip.
        // Binary lane: a 32-byte packed payload (Engram/fingerprint width).
        let binaryPayload = Data((0..<32).map { UInt8($0 & 0xFF) })
        // Float lane: a 384-d float32 embedding serialized little-endian.
        let floats: [Float] = (0..<384).map { Float($0) * 0.001 - 0.19 }
        var floatBytes = Data(capacity: 384 * 4)
        for f in floats { withUnsafeBytes(of: f.bitPattern.littleEndian) { floatBytes.append(contentsOf: $0) } }

        let roundTripID = UUID()
        _ = try await storage.rowStore.insert(
            table: "vector_rows",
            values: [
                "id": .uuid(roundTripID),
                "payload_binary": .blob(binaryPayload),
                "payload_float32": .blob(floatBytes),
                "model_id": .text("MiniLM-L6-v2"),
                "dim": .int(384)
            ]
        )

        let fetched = try await storage.rowStore.query(
            table: "vector_rows",
            where: .eq(Column(table: "vector_rows", name: "id"), .uuid(roundTripID))
        )
        #expect(fetched.count == 1, "\(backendName): vector-payload row present")
        #expect(fetched[0]["payload_binary"] == .blob(binaryPayload),
                "\(backendName): 32-byte binary vector payload round-trips byte-for-byte")
        #expect(fetched[0]["payload_float32"] == .blob(floatBytes),
                "\(backendName): 384-d float32 vector payload round-trips byte-for-byte")
        #expect(fetched[0]["dim"] == .int(384), "\(backendName): vector dimensionality preserved")

        // (2) Bulk hydration at scale: ≥1k vector rows load back fully.
        let bulkCount = 1_000
        for i in 0..<bulkCount {
            // Distinct 32-byte payload per row so a decode bug can't alias rows.
            let payload = Data((0..<32).map { UInt8((i + Int($0)) & 0xFF) })
            _ = try await storage.rowStore.insert(
                table: "vector_rows",
                values: [
                    "id": .uuid(UUID()),
                    "payload_binary": .blob(payload),
                    "payload_float32": .blob(floatBytes),
                    "model_id": .text("MiniLM-L6-v2"),
                    "dim": .int(384)
                ]
            )
        }

        let hydrated = try await storage.rowStore.query(table: "vector_rows", where: nil)
        #expect(hydrated.count == bulkCount + 1,
                "\(backendName): bulk hydration returns all \(bulkCount + 1) vector rows")
        // Every hydrated row must carry a 32-byte binary payload and a 384*4-byte float payload.
        let widthsOK = hydrated.allSatisfy { row in
            if case let .blob(b) = row["payload_binary"], b.count == 32,
               case let .blob(f) = row["payload_float32"], f.count == 384 * 4 {
                return true
            }
            return false
        }
        #expect(widthsOK, "\(backendName): every hydrated vector row preserves payload widths")

        // (3) Count and delete.
        let total = try await storage.rowStore.count(table: "vector_rows", where: nil)
        #expect(total == bulkCount + 1, "\(backendName): vector-row count")

        _ = try await storage.rowStore.delete(
            table: "vector_rows",
            where: .eq(Column(table: "vector_rows", name: "id"), .uuid(roundTripID))
        )
        let afterDelete = try await storage.rowStore.count(table: "vector_rows", where: nil)
        #expect(afterDelete == bulkCount, "\(backendName): vector-row count after delete")
    }
}
