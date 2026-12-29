#if CORPUSKIT_STANDALONE_PASSAGES
import PersistenceKit

/// The standalone passage-range table.
///
/// An optional kit of its own: a standalone engine opens it only when its index
/// unit is token windows. It is not a component of the standalone profile and
/// does not count in the profile version, so turning passages on never makes a
/// store read as below current.
public enum CorpusPassagesStore {
    /// One row per passage: a UTF-8 range over canonical text, never the text.
    public static let schemaDeclaration = SchemaDeclaration(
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
                    .text("policy_fingerprint", nullable: false),
                ],
                primaryKey: ["passage_id"]),
        ],
        indices: [
            IndexDeclaration(
                name: "idx_corpus_passages_content",
                table: "corpus_passages",
                columns: ["content_id"]),
        ])
}
#endif
