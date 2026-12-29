/// Picks the chunk clock seed from the persisted full-width `physical_time` and
/// `logical_count` columns as (physical, logical) pairs; node IDs play no part. Returns
/// nil for an empty estate. Pure, so both ports run it against the shared
/// `seed_selection` vectors.
///
/// Rows with negative physical time are dropped (only a typed backend can hold them) and
/// a negative logical count clamps to 0. A logical count above the packed field is kept
/// as stored: the seeded generator's next send carries past it, so the next stamp is
/// still strictly after every stored row (SPEC I-26). The greatest (physical, logical)
/// wins.
func selectChunkSeed(_ rows: [(physical: Int64, logical: Int32)]) -> (physical: Int64, logical: Int32)? {
    var latest: (physical: Int64, logical: Int32)?
    for row in rows where row.physical >= 0 {
        let candidate = (physical: row.physical, logical: max(row.logical, 0))
        if latest.map({ (candidate.physical, candidate.logical) > ($0.physical, $0.logical) }) ?? true {
            latest = candidate
        }
    }
    return latest
}
