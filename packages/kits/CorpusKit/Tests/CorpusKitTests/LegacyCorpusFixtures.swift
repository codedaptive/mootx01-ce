
import Foundation
import PersistenceKit
import SubstrateTypes
import SynapseKit

@testable import CorpusKit

enum LegacyCorpusFixtures {


    static let legacyChunksDeclaration = SchemaDeclaration(
        kitID: "CorpusKit",
        version: 2,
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
                    .json("ext", nullable: true)
                ],
                primaryKey: ["id"]
            )
        ],
        indices: [
            IndexDeclaration(name: "idx_chunks_source", table: "chunks", columns: ["source_id"]),
            IndexDeclaration(name: "idx_chunks_hlc", table: "chunks", columns: ["hlc"])
        ]
    )

    static let legacyVectorsDeclaration = SchemaDeclaration(
        kitID: "SynapseKit",
        version: 3,
        tables: [
            TableDeclaration(
                name: "vectors",
                columns: [
                    .uuid("id"),
                    .text("item_id", nullable: false),
                    .int("vector_index", nullable: false),
                    .text("model_id", nullable: false),
                    .text("model_version", nullable: false),
                    .int("kind", nullable: false),
                    .int("dim", nullable: false),
                    .blob("payload", nullable: false),
                    .float("scale", nullable: true),
                    .timestamp("filed_at", nullable: false),
                    .json("ext", nullable: true)
                ],
                primaryKey: ["id"],
                uniqueConstraints: [["item_id", "vector_index", "model_id"]]
            )
        ],
        indices: [
            IndexDeclaration(name: "idx_vectors_item", table: "vectors",
                             columns: ["item_id"], unique: false),
            IndexDeclaration(name: "idx_vectors_model_item", table: "vectors",
                             columns: ["model_id", "item_id"], unique: false)
        ]
    )

    static var legacyCorpusLaneDeclaration: SchemaDeclaration {
        SchemaDeclaration(
            kitID: "LegacyCorpusLane",
            version: legacyChunksDeclaration.version + legacyVectorsDeclaration.version,
            tables: legacyChunksDeclaration.tables + legacyVectorsDeclaration.tables,
            indices: legacyChunksDeclaration.indices + legacyVectorsDeclaration.indices
        )
    }

    static var currentCorpusLaneDeclaration: SchemaDeclaration {
        SchemaDeclaration(
            kitID: "CurrentCorpusLane",
            version: BundleStore.schemaDeclaration.version + VectorStore.schemaDeclaration.version,
            tables: BundleStore.schemaDeclaration.tables + VectorStore.schemaDeclaration.tables,
            indices: BundleStore.schemaDeclaration.indices + VectorStore.schemaDeclaration.indices
        )
    }
}
