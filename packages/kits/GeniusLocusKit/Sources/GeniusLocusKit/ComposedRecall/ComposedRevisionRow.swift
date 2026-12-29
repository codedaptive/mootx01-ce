/// A member drawer's revision facts as `applyRevisions` reads them: its
/// lineage and its raw lifecycle state (`State.rawValue`). `applyRevisions`
/// decodes the raw through LocusKit's public `State`: a Cluster-A state is
/// living, `superseded` is superseded, and every other raw (retired,
/// rejected, tombstoned or undeclared) takes no part in revision marking.
public struct ComposedRevisionRow: Sendable, Equatable {
    /// The drawer's storage id.
    public let id: String
    /// The drawer's content lineage (`lineageID`), lowercased.
    public let lineage: String
    /// The drawer's raw lifecycle state.
    public let stateRaw: Int

    /// Memberwise initializer.
    public init(id: String, lineage: String, stateRaw: Int) {
        self.id = id
        self.lineage = lineage
        self.stateRaw = stateRaw
    }
}
