import PersistenceKit

extension CorpusSplitComponents {

    /// The one-row-per-basis metadata table as it is at the split. The legacy
    /// profiles create it in their last step.
    package static let basisMetaTable = TableDeclaration(
        name: "corpus_provider_basis_meta",
        columns: [
            .text("model_id", nullable: false),
            .text("model_version", nullable: false),
            .timestamp("trained_at", nullable: false),
            .int("trained_chunk_count", nullable: false)
        ],
        primaryKey: ["model_id", "model_version"])

    /// The provider-basis component at the split.
    static let basis = SchemaDeclaration(
        kitID: "CorpusKitBasis",
        version: 5,
        tables: [
            TableDeclaration(
                name: "corpus_provider_basis",
                columns: [
                    .text("model_id", nullable: false),
                    .text("model_version", nullable: false),
                    ColumnDeclaration(name: "part_index", type: .int, nullable: false, defaultValue: .int(0)),
                    .blob("basis", nullable: false),
                    .timestamp("trained_at", nullable: false),
                    .int("trained_chunk_count", nullable: false),
                    .json("ext", nullable: true)
                ],
                primaryKey: ["model_id", "model_version", "part_index"]
            ),
            basisMetaTable
        ]
    )
}
