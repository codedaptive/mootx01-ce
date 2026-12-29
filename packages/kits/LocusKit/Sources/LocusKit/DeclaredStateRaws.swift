import PersistenceKit
import SubstrateTypes

/// The declared RowState raws that every LocusKit liveness reader branches on.
///
/// A state raw is the 6-bit field `adjectiveBitmap & 0x3F`, stored in the
/// generated column `g_state_cluster`. Only the raws named here are states.
/// The typed accessors (`Drawer.state`, `KGFact.state`) read every other raw
/// (4-15, 20-31, 34-63) as `.rejected`, so each reader in this kit treats an
/// undeclared raw exactly as raw 32. Readers name these sets rather than
/// compare the raw with the cluster boundary `RowState.activeClusterUpperBoundRaw`:
/// `< 16` admits the undeclared raws 4-15, which the accessor does not.
///
/// The partial fact-vector indices keep their original `< 16` and `>= 16`
/// terms (`DrawerStore.factVectorDebtPredicate` and
/// `DrawerStore.retiredFactVectorHolderPredicate`). Those values are not
/// changed here, because an index is created once and populated estates keep
/// the WHERE it was created with. The debt reads AND the declared-set
/// membership onto the index predicate. The holder reads add a second query
/// for the undeclared raws 4-15, which sit below the holder index's floor.
enum DeclaredStateRaws {
    /// Cluster A, currently believed: active (0), pending (1), contested (2),
    /// accepted (3).
    static let currentlyBelieved: [Int64] = [0, 1, 2, 3]

    /// Cluster B, knew past: superseded (16), decayed (17), withdrawn (18),
    /// expired (19).
    static let knewPast: [Int64] = [16, 17, 18, 19]

    /// Cluster C, the terminal raw: rejected (32). The tombstone (33) is not a
    /// member here because the evaluator drops it before the cluster filters
    /// run (`BitmapEvaluator` rejects state 33 ahead of `.knewOnceAndErased`
    /// and `.stateInCluster(.terminal)`), and storage readers guard it through
    /// `tombstonedAt`.
    static let terminal: [Int64] = [32]

    /// The undeclared raws between Cluster A and Cluster B. They carry Cluster
    /// A's bit pattern but no declared state, so they read as `.rejected`.
    static let undeclaredBelowKnewPast: ClosedRange<Int64> = 4...15

    /// The raws a fact-extraction source may carry: Cluster A plus superseded
    /// (16). A superseded source keeps its extractable evidence.
    static let factExtractionSource: [Int64] = currentlyBelieved + [Int64(RowState.superseded.rawValue)]

    /// Whether `raw` is one of the raws in `set`.
    static func contains(_ raw: Int64, _ set: [Int64]) -> Bool {
        set.contains(raw)
    }

    /// Whether `raw` is a declared Cluster A raw. A row carrying it is
    /// currently believed.
    static func isCurrentlyBelieved(_ raw: Int64) -> Bool {
        contains(raw, currentlyBelieved)
    }

    /// The SQL predicate `column IN (set)`, the storage form of `contains`
    /// over the same raws. Its literal rendering names exactly the raws in
    /// `set`, so a query built from it admits no undeclared raw.
    static func membership(_ column: Column, _ set: [Int64]) -> StoragePredicate {
        .in(column, set.map { TypedValue.int($0) })
    }
}
