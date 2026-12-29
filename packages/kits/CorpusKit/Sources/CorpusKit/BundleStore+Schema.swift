import PersistenceKit

extension BundleStore {
    package static let stampColumns: [ColumnDeclaration] = [
        .int("physical_time", nullable: false),
        .int("logical_count", nullable: false),
        .int("node_id", nullable: false)
    ]
    package static let hlcIndex = IndexDeclaration(
        name: "idx_chunks_hlc", table: "chunks", columns: stampColumns.map(\.name) + ["id"])

    public static let schemaDeclaration: SchemaDeclaration = {
        let chunks = TableDeclaration(
            name: "chunks",
            columns: [
                .uuid("id"),
                .text("source_id", nullable: false),
                .int("start_offset", nullable: false),
                .int("length", nullable: false),
                .text("text", nullable: false),
                ColumnDeclaration(name: "hlc", type: .hlc, nullable: false)
            ] + stampColumns + [
                .json("metadata", nullable: false),
                .timestamp("created_at", nullable: false),
                .json("ext", nullable: true),
                .blob("content_hash", nullable: true)
            ],
            primaryKey: ["id"], appendOnly: false, hashable: true)
        return SchemaDeclaration(
            kitID: "CorpusKit", version: 5,
            tables: [
                chunks,
                TableDeclaration(
                    name: "corpus_metadata",
                    columns: [.text("source_id", nullable: false), .blob("merkle_root", nullable: true)],
                    primaryKey: ["source_id"])
            ],
            indices: [
                IndexDeclaration(name: "idx_chunks_source", table: chunks.name, columns: ["source_id"]),
                hlcIndex
            ],
            migrations: [Migration(fromVersion: 0, toVersion: 5, operations: [])])
    }()
}
