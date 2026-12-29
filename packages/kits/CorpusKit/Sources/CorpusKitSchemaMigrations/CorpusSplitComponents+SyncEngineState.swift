import PersistenceKit

extension CorpusSplitComponents {

    /// The sync-engine-state component at the split.
    static let syncEngineState = SchemaDeclaration(
        kitID: "CorpusKitSyncEngineState",
        version: 1,
        tables: [
            TableDeclaration(
                name: "corpus_sync_engine_state",
                columns: [
                    .text("engine_kind", nullable: false),
                    .text("initialization_state", nullable: false)
                ],
                primaryKey: ["engine_kind"]
            )
        ]
    )
}
