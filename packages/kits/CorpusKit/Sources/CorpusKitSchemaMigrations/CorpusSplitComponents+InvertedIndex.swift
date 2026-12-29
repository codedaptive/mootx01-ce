import PersistenceKit

extension CorpusSplitComponents {

    /// The BM25 inverted-index component at the split.
    static let invertedIndex = SchemaDeclaration(
        kitID: "InvertedIndexStore",
        version: 1,
        tables: [
            TableDeclaration(
                name: "iix_termfreqs",
                columns: [
                    .text("term"),
                    .text("item_id"),
                    .int("freq")
                ],
                primaryKey: ["term", "item_id"]
            ),
            TableDeclaration(
                name: "iix_doclens",
                columns: [
                    .text("item_id"),
                    .int("length")
                ],
                primaryKey: ["item_id"]
            )
        ],
        indices: [
            IndexDeclaration(
                name: "idx_iix_tf_item",
                table: "iix_termfreqs",
                columns: ["item_id"]
            )
        ]
    )
}
