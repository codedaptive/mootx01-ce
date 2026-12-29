#if CORPUSKIT_STANDALONE_PASSAGES
import PersistenceKit

extension CorpusSplitComponents {

    /// The index-configuration component at the split.
    static let indexConfiguration = SchemaDeclaration(
        kitID: "CorpusKitIndexConfiguration",
        version: 1,
        tables: [
            TableDeclaration(
                name: "corpus_index_configuration",
                columns: [
                    .int("singleton_id", nullable: false),
                    .int("policy_version", nullable: false),
                    .text("policy_fingerprint", nullable: false),
                    .text("tokenizer_id", nullable: false),
                    .int("window_tokens", nullable: true),
                    .int("overlap_tokens", nullable: true)
                ],
                primaryKey: ["singleton_id"]
            )
        ]
    )
}
#endif
