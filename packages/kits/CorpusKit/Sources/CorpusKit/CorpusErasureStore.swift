// CorpusErasureStore.swift
//
// Immutable standalone erasure facts. Every source/stamp has its own UUIDv5
// key; coverage, identity and the chunk clock consume the maximum held stamp.

import Crypto
import Foundation
import PersistenceKit
import SubstrateTypes

/// Immutable erasure facts for standalone Corpus storage. Facts outlive content,
/// recall teardown and re-ingest; repeated and concurrent facts fold on read.
public actor CorpusErasureStore {
    /// The replicated fact table.
    public static let tableName = "corpus_erasures"
    let storage: any Storage

    /// An independent version-one declaration, applied by standalone Corpus open.
    /// Storage permits local scrubbing elsewhere; these fact rows are write-once.
    public static let schemaDeclaration = SchemaDeclaration(
        kitID: "CorpusKitErasures", version: 1,
        tables: [TableDeclaration(
            name: tableName,
            columns: [.uuid("id"), .text("source_id", nullable: false),
                      .int("physical_time", nullable: false), .int("logical_count", nullable: false),
                      .int("node_id", nullable: false)],
            primaryKey: ["id"])], indices: [])

    /// Use an estate whose erasure declaration has already been applied.
    public init(storage: any Storage) { self.storage = storage }

    // The first 16 SHA-256 bytes of UTF-8 "CorpusKit.erasureNamespace:".
    // These raw namespace bytes are a wire constant, not an RFC-versioned UUID.
    private static let namespaceBytes: [UInt8] = [
        0x92, 0xbe, 0xcb, 0x59, 0xe7, 0xeb, 0xa5, 0x55,
        0x9c, 0x7d, 0x75, 0x51, 0x18, 0x3c, 0xe0, 0xb8
    ]

    /// RFC 4122 UUIDv5 over `sourceID US physicalTime US logicalCount US nodeID`,
    /// with stamp fields spelled as base-10 ASCII and a fixed raw namespace.
    public static func erasureUUID(for sourceID: String, stamp: HLC) -> UUID {
        var input = Data(namespaceBytes)
        input.append(contentsOf: "\(sourceID)\u{1F}\(stamp.physicalTime)\u{1F}\(stamp.logicalCount)\u{1F}\(stamp.nodeID)".utf8)
        var bytes = Array(Insecure.SHA1.hash(data: input))
        bytes[6] = (bytes[6] & 0x0f) | 0x50
        bytes[8] = (bytes[8] & 0x3f) | 0x80
        return UUID(uuid: (bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
                           bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15]))
    }

    /// The maximum stamp of every held fact for the source, or nil. Corrupt stored
    /// facts are operational failures, never evidence of an absent frontier.
    public func erasureStamp(sourceID: String) async throws -> HLC? {
        try await Self.heldStamp(sourceID: sourceID, rows: storage.rowStore)
    }

    /// Every immutable fact in deterministic (sourceID, stamp) order.
    public func allErasures() async throws -> [(sourceID: String, stamp: HLC)] {
        let rows = try await storage.rowStore.query(
            table: Self.tableName, where: nil, orderBy: [], limit: nil, offset: nil)
        return try rows.map(Self.storedFact).sorted {
            Array($0.sourceID.utf8) == Array($1.sourceID.utf8)
                ? $0.stamp < $1.stamp : $0.sourceID.utf8.lexicographicallyPrecedes($1.sourceID.utf8)
        }
    }

    /// Insert this fact once as a local write and return the folded source frontier.
    @discardableResult
    public func recordErasure(sourceID: String, stamp: HLC) async throws -> HLC {
        try await storage.transaction(isolation: .serializable) { txn in
            try await Self.merge(sourceID: sourceID, stamp: stamp, rows: txn.rowStore, sync: false)
        }
    }

    @discardableResult
    func recordErasure(sourceID: String, stamp: HLC, into rows: any RowStore) async throws -> HLC {
        try await Self.merge(sourceID: sourceID, stamp: stamp, rows: rows, sync: false)
    }

    /// Validated fact stamps seed the clock; malformed held facts make Corpus open throw.
    func seedStamps() async throws -> [(physical: Int64, logical: Int32)] {
        try await allErasures().map { (physical: $0.stamp.physicalTime, logical: $0.stamp.logicalCount) }
    }
}
