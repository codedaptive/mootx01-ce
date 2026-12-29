import Foundation
import SubstrateML
import PersistenceKit

extension LocusKitSchema {
    // MARK: - recall_trace
    //
    // RecallTraceItem persistence per NEURONKIT_SPEC § 12.2. One row per
    // drawer returned by a recall operation. The `used` flag (bit 0 of
    // operationalBitmap) is set by `markRecallTraceUsed(id:now:)` and
    // `markRecallTracesUsed(target:since:now:)`, and the reward source reads
    // it (NEURONKIT_SPEC § 9 C-15); Bradley-Terry uses this distinction when computing
    // tournament weights (cookbook §8.12).
    //
    // operationalBitmap reservation:
    //   bit 0   used                         ASSIGNED
    //   bits 1–63  FREE (63 bits headroom)
    //
    // `score` is REAL nullable: the recall may not produce a score for
    // every row (e.g. ordered-by-capture-time queries).
    // `recalledAt` is TEXT ISO8601 (fleet date-storage rule).
    //
    // Lane-attribution trio (v15): `door` names the
    // tool/recipe that issued the recall, `composition` the lane
    // composition active at trace time, `laneRanks` the target's 1-based
    // per-lane rank packed as JSON (RecallTraceItem.packLaneRanks). All
    // nullable TEXT; NULL = written without attribution (pre-v15 rows,
    // plain locus-verb traces). No query text is stored (privacy ruling).
    static let recallTraceTable = TableDeclaration(
        name: "recall_trace",
        columns: [
            .text("id"),
            .text("target"),
            .timestamp("recalledAt"),
            // score: REAL nullable (TypedValue.float). PersistenceKit
            // exposes Double precision via the .float column type.
            .float("score", nullable: true),
            .bitmap("operationalBitmap"),
            .text("door", nullable: true),
            .text("composition", nullable: true),
            .text("laneRanks", nullable: true),
            .json("ext", nullable: true)
        ],
        primaryKey: ["id"]
    )
}
