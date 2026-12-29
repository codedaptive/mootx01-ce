import Foundation
import SubstrateML
import PersistenceKit

extension LocusKitSchema {
    // MARK: - diary
    //
    // operationalBitmap default 0 = eventClass .capture, severity
    // .trace, actorClass .user, batch .standalone,
    // requiresFollowup false. Same headroom convention.
    //
    // reward (REAL nullable): explicit quality signal written at
    // diary-entry time; nil means no explicit reward
    // (daemon falls back to RecallTraceItem.used). Populated by
    // callers that have a quality signal (user rating, model confidence,
    // etc.). See DiaryEntry.reward and NEURONKIT_SPEC § 9 C-15.
    //
    // rewardProvenance (TEXT nullable): human-readable tag for how
    // `reward` was derived (e.g. "user-rating", "model-confidence").
    // Nil when reward is nil.
    static let diaryTable = TableDeclaration(
        name: "diary",
        columns: [
            .text("id"),
            .text("agentName"),
            .text("entry"),
            .text("topic"),
            .text("wing"),
            .text("room"),
            .timestamp("filedAt"),
            .text("embeddingModelID"),
            .timestamp("tombstonedAt", nullable: true),
            .text("removedByBatch", nullable: true),
            .bitmap("operationalBitmap"),
            // Explicit reward channel (NEURONKIT_SPEC § 9 C-15).
            // REAL nullable: 0.0–1.0 quality score or nil.
            .float("reward", nullable: true),
            // Provenance tag for the reward value. TEXT nullable.
            .text("rewardProvenance", nullable: true),
            .json("ext", nullable: true)
        ],
        primaryKey: ["id"]
    )
}
