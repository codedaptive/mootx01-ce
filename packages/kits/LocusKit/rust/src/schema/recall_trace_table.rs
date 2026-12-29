use super::*;

// ---------------------------------------------------------------------------
// recall_trace
// ---------------------------------------------------------------------------

/// RecallTraceItem persistence per NEURONKIT_SPEC § 12.2. One row per
/// drawer returned by a recall operation. The `used` flag (bit 0 of
/// operationalBitmap) is flipped to 1 when the reward path consumes
/// the row; Bradley-Terry uses this distinction when computing
/// tournament weights (cookbook §8.12).
///
/// operationalBitmap reservation:
///   bit 0   used                         ASSIGNED
///   bits 1–63  FREE (63 bits headroom)
///
/// `score` is REAL nullable: the recall may not produce a score for
/// every row (e.g. ordered-by-capture-time queries). `recalledAt` is
/// the TEXT ISO8601 timestamp (fleet date-storage rule); PersistenceKit
/// stores it as `ColumnType::Timestamp`.
pub(super) fn recall_trace_table() -> TableDeclaration {
    TableDeclaration {
        name: "recall_trace".to_string(),
        columns: vec![
            ColumnDeclaration::text("id"),
            ColumnDeclaration::text("target"),
            ColumnDeclaration::timestamp("recalledAt"),
            ColumnDeclaration::float("score").nullable(),
            ColumnDeclaration::bitmap("operationalBitmap"),
            // Lane-attribution trio (v15): door names the
            // tool/recipe that issued the recall, composition the lane
            // composition at trace time, laneRanks the target's 1-based
            // per-lane rank packed as JSON (RecallTraceItem::pack_lane_ranks).
            // All nullable; NULL = written without attribution.
            ColumnDeclaration::text("door").nullable(),
            ColumnDeclaration::text("composition").nullable(),
            ColumnDeclaration::text("laneRanks").nullable(),
            ColumnDeclaration::json("ext").nullable(),
        ],
        primary_key: vec!["id".to_string()],
        unique_constraints: Vec::new(),
        generated_columns: Vec::new(),
        append_only: false,
        hashable: false,
    }
}
