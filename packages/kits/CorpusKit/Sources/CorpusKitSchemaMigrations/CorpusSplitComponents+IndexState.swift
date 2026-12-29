import PersistenceKit

extension CorpusSplitComponents {

    /// The partial index over the soft-removed rows whose shared rows are kept, as
    /// it is at the split. The legacy profiles add it in their shared-rows steps.
    package static let sharedRowsRetainedIndex = IndexDeclaration(
        name: "idx_corpus_index_state_shared_rows_retained",
        table: "corpus_index_state", columns: ["content_id"],
        // 65537 = bit 0 (removed) | bit 16 (shared rows retained). The value is
        // frozen at the split, so it is a literal and not the live bit constants.
        predicate: .bitmaskAll(
            Column(table: "corpus_index_state", name: "operational_bitmap"), mask: 65537))

    /// The index-state component at the split.
    static let indexState = SchemaDeclaration(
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
        indices: [sharedRowsRetainedIndex]
    )
}
