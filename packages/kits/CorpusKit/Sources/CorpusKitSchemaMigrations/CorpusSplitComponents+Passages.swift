#if CORPUSKIT_STANDALONE_PASSAGES
import PersistenceKit

extension CorpusSplitComponents {

    /// The passage-range kit at the split. It is optional: only a standalone store
    /// bound to token windows holds its table, so it is in neither component list.
    package static let passages = SchemaDeclaration(
        kitID: "CorpusKitPassages",
        version: 1,
        tables: [
            TableDeclaration(
                name: "corpus_passages",
                columns: [
                    .text("passage_id", nullable: false),
                    .text("content_id", nullable: false),
                    .int("revision", nullable: false),
                    .text("digest", nullable: false),
                    .int("utf8_start", nullable: false),
                    .int("utf8_length", nullable: false),
                    .text("policy_fingerprint", nullable: false)
                ],
                primaryKey: ["passage_id"]
            )
        ],
        indices: [
            IndexDeclaration(
                name: "idx_corpus_passages_content",
                table: "corpus_passages",
                columns: ["content_id"]
            )
        ]
    )
}
#endif
