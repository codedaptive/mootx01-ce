import CorpusKit
import Foundation
import PersistenceKit
import SubstrateTypes

package enum LegacyBundleFixture {
    package static let legacyBundleStoreV3Declaration = SchemaDeclaration(
        kitID: "CorpusKit",
        version: 3,
        tables: [
            TableDeclaration(
                name: "chunks",
                columns: [
                    .uuid("id"),
                    .text("source_id", nullable: false),
                    .int("start_offset", nullable: false),
                    .int("length", nullable: false),
                    .text("text", nullable: false),
                    ColumnDeclaration(name: "hlc", type: .hlc, nullable: false),
                    .json("metadata", nullable: false),
                    .timestamp("created_at", nullable: false),
                    .json("ext", nullable: true),
                    .blob("content_hash", nullable: true)
                ],
                primaryKey: ["id"],
                appendOnly: false,
                hashable: true
            ),
            TableDeclaration(
                name: "corpus_metadata",
                columns: [
                    .text("source_id", nullable: false),
                    .blob("merkle_root", nullable: true)
                ],
                primaryKey: ["source_id"]
            )
        ],
        indices: [
            IndexDeclaration(name: "idx_chunks_source", table: "chunks", columns: ["source_id"]),
            IndexDeclaration(name: "idx_chunks_hlc", table: "chunks", columns: ["hlc"])
        ]
    )

    static let fixtureNow = Date(timeIntervalSince1970: 1_600_000_000)

    static let legacySources: [(sourceID: String, text: String)] = [
        ("drawer-legacy-1", "First legacy drawer content preserved verbatim in the chunk lane."),
        ("drawer-legacy-2", "Second legacy drawer content, also copied into chunks.")
    ]

    static func legacyV3ContentHash(at index: Int) -> Data {
        Data(repeating: UInt8(0xA0 + index), count: 32)
    }

    static func legacyV3MerkleRoot(at index: Int) -> Data {
        Data(repeating: UInt8(0xC0 + index), count: 32)
    }

    package static func buildLegacyV3BundleStore(storage: any Storage) async throws {
        try await storage.migrate(to: legacyBundleStoreV3Declaration)
        for (index, source) in legacySources.enumerated() {
            let chunkID = Chunk.deriveID(sourceID: source.sourceID, startOffset: 0, text: source.text)
            _ = try await storage.rowStore.insert(table: "chunks", values: [
                "id": .uuid(chunkID),
                "source_id": .text(source.sourceID),
                "start_offset": .int(0),
                "length": .int(Int64(source.text.count)),
                "text": .text(source.text),
                "hlc": .hlc(HLC(physicalTime: Int64(index + 1), logicalCount: 0, nodeID: 1)),
                "metadata": .json(Data("{}".utf8)),
                "created_at": .timestamp(fixtureNow),
                "ext": .null,
                "content_hash": .blob(legacyV3ContentHash(at: index))
            ])
            _ = try await storage.rowStore.insert(table: "corpus_metadata", values: [
                "source_id": .text(source.sourceID),
                "merkle_root": .blob(legacyV3MerkleRoot(at: index))
            ])
        }
    }
}
