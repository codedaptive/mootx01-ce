import PersistenceKit

extension BasisStore {

    /// Schema declaration for the basis part table and the basis metadata table.
    ///
    /// `corpus_provider_basis` holds one row per part of a basis blob, keyed by
    /// (model_id, model_version, part_index). `corpus_provider_basis_meta` holds
    /// one row per (model_id, model_version). Neither is append-only: a retrain
    /// replaces the rows of its key.
    public static let schemaDeclaration = SchemaDeclaration(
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
        ],
        indices: [],
        migrations: [
            Migration(
                fromVersion: 2,
                toVersion: 3,
                operations: [
                    .addColumn(
                        table: "corpus_provider_basis",
                        column: ColumnDeclaration(name: "part_index", type: .int, nullable: false, defaultValue: .int(0))
                    )
                ]
            ),
            Migration(
                fromVersion: 3,
                toVersion: 4,
                operations: [
                    .custom(
                        sqlite: """
                        CREATE TABLE "corpus_provider_basis__v4" (
                          "model_id" TEXT NOT NULL,
                          "model_version" TEXT NOT NULL,
                          "part_index" INTEGER NOT NULL DEFAULT 0,
                          "basis" BLOB NOT NULL,
                          "trained_at" TEXT NOT NULL,
                          "trained_chunk_count" INTEGER NOT NULL,
                          "ext" BLOB,
                          PRIMARY KEY ("model_id", "model_version", "part_index")
                        );
                        INSERT INTO "corpus_provider_basis__v4"
                          ("model_id", "model_version", "part_index", "basis", "trained_at", "trained_chunk_count", "ext")
                          SELECT "model_id", "model_version", "part_index", "basis", "trained_at", "trained_chunk_count", "ext"
                          FROM "corpus_provider_basis";
                        DROP TABLE "corpus_provider_basis";
                        ALTER TABLE "corpus_provider_basis__v4" RENAME TO "corpus_provider_basis";
                        """,
                        postgresql: nil
                    )
                ]
            ),
            Migration(fromVersion: 4, toVersion: 5, operations: [.createTable(basisMetaTable)])
        ]
    )
}
