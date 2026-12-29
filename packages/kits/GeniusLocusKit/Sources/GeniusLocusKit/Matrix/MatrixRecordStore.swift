import Foundation
import PersistenceKit
import SubstrateTypes

/// Typed row persistence. No method encodes or binds a complete matrix.
/// The refresh owner serializes generation publication; calibration uses its
/// own transactions and is deliberately absent from generation writes.
public actor MatrixRecordStore {
    public static let batchSize = 256
    public static let defaultCellLimit = 1_000_000
    public static let schemaDeclaration = SchemaDeclaration(
        kitID: "GeniusLocusKitMatrixRecords", version: 2,
        tables: [
            TableDeclaration(name: "matrix_state", columns: [
                .text("estate_id", nullable: false), .text("active_generation", nullable: true),
                .text("migration_phase", nullable: false), .int("reclaimed_bytes", nullable: false),
                .text("reason", nullable: true), .json("ext", nullable: true)
            ], primaryKey: ["estate_id"]),
            TableDeclaration(name: "matrix_generations", columns: [
                .text("estate_id", nullable: false), .text("generation", nullable: false),
                .text("phase", nullable: false), .int("cell_count", nullable: false),
                .int("live_row_count", nullable: false),
                .int("last_physical_ms"), .int("last_logical"), .int("last_node"),
                .int("temporal_physical_ms"), .int("temporal_logical"), .int("temporal_node"),
                .int("decayed_as_of_ms", nullable: false),
                .timestamp("updated_at", nullable: false), .json("ext", nullable: true)
            ], primaryKey: ["estate_id", "generation"]),
            TableDeclaration(name: "matrix_cells", columns: [
                .text("estate_id", nullable: false), .text("generation", nullable: false),
                .text("cell_id", nullable: false), .text("family", nullable: false),
                .text("a_field", nullable: false), .text("a_kind", nullable: false),
                .text("a_value", nullable: false), .text("b_field", nullable: false),
                .text("b_kind", nullable: false), .text("b_value", nullable: false),
                .int("lag", nullable: false), .int("count", nullable: true),
                .float("decayed", nullable: true), .json("ext", nullable: true)
            ], primaryKey: ["estate_id", "generation", "cell_id"]),
            TableDeclaration(name: "matrix_calibration", columns: [
                .text("estate_id", nullable: false), .text("model_id", nullable: false),
                .int("bucket", nullable: false), .int("count", nullable: false),
                .float("success_rate", nullable: false), .float("updated_seconds", nullable: true),
                .json("ext", nullable: true)
            ], primaryKey: ["estate_id", "model_id", "bucket"])
        ])

    let storage: any Storage
    public init(storage: any Storage) { self.storage = storage }

    /// Create the matrix tables when the storage does not hold them. For the
    /// estate upgrade; an open estate uses `attach()`.
    public func prepare() async throws {
        try await storage.open(schema: Self.schemaDeclaration)
    }

    /// Open the matrix tables on an open estate. An estate that records the
    /// current composite must already hold them, else this throws
    /// `EstateFormatError.migrationRequired`; any other store gets them when
    /// they are absent (`GeniusLocusKitSchema.openComponent(_:on:)`).
    func attach() async throws {
        try await GeniusLocusKitSchema.openComponent(Self.schemaDeclaration, on: storage)
    }

    package static func estateKey(_ id: UUID) -> String { id.uuidString.lowercased() }
    package static func estatePredicate(_ table: String, _ estateID: UUID) -> StoragePredicate {
        .eq(Column(table: table, name: "estate_id"), .text(estateKey(estateID)))
    }
    static func generationPredicate(_ table: String, _ estateID: UUID, _ generation: String) -> StoragePredicate {
        .and([estatePredicate(table, estateID), .eq(Column(table: table, name: "generation"), .text(generation))])
    }

    package static func watermark(_ row: StorageRow, prefix: String) throws -> HLC {
        guard case let .int(physical)? = row[prefix + "_physical_ms"],
              case let .int(logical)? = row[prefix + "_logical"], let logical32 = Int32(exactly: logical),
              case let .int(node)? = row[prefix + "_node"], let node32 = Int32(exactly: node) else {
            throw MatrixRecordError.corrupt("invalid matrix watermark")
        }
        return HLC(physicalTime: physical, logicalCount: logical32, nodeID: node32)
    }

    package static func text(_ v: [String: TypedValue], _ key: String) -> String {
        if case let .text(value)? = v[key] { return value }; return ""
    }
    package static func int(_ v: [String: TypedValue], _ key: String) -> Int64 {
        if case let .int(value)? = v[key] { return value }; return 0
    }
}
