/// Logical position key for resident-array slot matching.
///
/// The resident binary array can accumulate multiple slots for the same
/// logical position (itemID, vectorIndex, modelID) when modelVersion changes
/// across upserts: the table's UNIQUE constraint (item_id, vector_index,
/// model_id, generation) excludes modelVersion, so the table keeps one row
/// per position and generation, but the in-memory array retains a slot
/// per unique VectorRecordKey — which includes modelVersion. Using logical
/// position rather than full VectorRecordKey equality allows replacement
/// detection and deletion to cover stale modelVersion slots.
struct VKLogicalPos: Hashable {
    let itemID: String
    let vectorIndex: UInt32
    let modelID: String
}
