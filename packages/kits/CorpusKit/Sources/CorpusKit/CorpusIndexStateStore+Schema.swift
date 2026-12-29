import PersistenceKit

extension CorpusIndexStateStore {

    static let sharedRowsRetainedPredicate: StoragePredicate = .bitmaskAll(
        Column(table: "corpus_index_state", name: "operational_bitmap"),
        mask: indexBitRemoved | indexBitSharedRowsRetained)

    /// The partial index over the soft-removed rows whose shared rows are kept.
    /// Shared by the declaration and its v4 to v5 migration.
    static let sharedRowsRetainedIndex = IndexDeclaration(
        name: "idx_corpus_index_state_shared_rows_retained",
        table: "corpus_index_state", columns: ["content_id"], predicate: sharedRowsRetainedPredicate)

    public static let schemaDeclaration = SchemaDeclaration(
        kitID: "CorpusKitIndexState",
        version: 5,
        tables: [
            TableDeclaration(
                name: "corpus_index_state",
                columns: [
                    .text("content_id", nullable: false),
                    .int("revision", nullable: false),
                    .text("digest", nullable: false),
                    .int("index_version", nullable: false),
                    .text("applied_cursor", nullable: true),
                    .timestamp("updated_at", nullable: false),
                    .bitmap("operational_bitmap", default: 0)
                ],
                primaryKey: ["content_id"]
            ),
            TableDeclaration(
                name: "corpus_bitmap_generation",
                columns: [
                    .int("singleton_id", nullable: false),
                    ColumnDeclaration(
                        name: "basis_generation",
                        type: .int, nullable: false,
                        defaultValue: .int(0))
                ],
                primaryKey: ["singleton_id"]
            )
        ],
        indices: [sharedRowsRetainedIndex],
        migrations: [
            Migration(fromVersion: 1, toVersion: 2, operations: [
                .addColumn(
                    table: "corpus_index_state",
                    column: .bitmap("operational_bitmap", default: 0)),
                .createTable(
                    TableDeclaration(
                        name: "corpus_bitmap_generation",
                        columns: [
                            .int("singleton_id", nullable: false),
                            ColumnDeclaration(
                                name: "basis_generation",
                                type: .int, nullable: false,
                                defaultValue: .int(0))
                        ],
                        primaryKey: ["singleton_id"]))
            ]),
            Migration(fromVersion: 2, toVersion: 3, operations: [
                .addColumn(
                    table: "corpus_index_state",
                    column: ColumnDeclaration(
                        name: "composition_policy",
                        type: .text, nullable: false,
                        defaultValue: .text("")))
            ]),
            Migration(fromVersion: 3, toVersion: 4, operations: [
                .dropColumn(table: "corpus_index_state", columnName: "composition_policy")
            ]),
            Migration(fromVersion: 4, toVersion: 5, operations: [.addIndex(sharedRowsRetainedIndex)])
        ]
    )
}
