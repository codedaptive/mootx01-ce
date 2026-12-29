import PersistenceKit

/// The (physical_time, logical_count) pairs of stored `chunks` or
/// `corpus_erasures` rows, the input `selectChunkSeed` takes. A row whose two
/// columns are not integers, or whose logical count does not fit Int32,
/// contributes nothing.
func seedPairs(_ rows: [StorageRow]) -> [(physical: Int64, logical: Int32)] {
    rows.compactMap { row in
        guard case let .int(physical)? = row["physical_time"],
              case let .int(logical)? = row["logical_count"],
              let logical32 = Int32(exactly: logical) else { return nil }
        return (physical: physical, logical: logical32)
    }
}
