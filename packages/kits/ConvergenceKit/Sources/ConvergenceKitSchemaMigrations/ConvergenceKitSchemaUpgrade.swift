/// What `upgradeConvergenceKitSchema(storage:admission:)` did to one side
/// declaration: its ledger version before the routine ran and after. Both are
/// 0 when the store holds no ledger row for `kitID`, and they are equal when no
/// hop ran.
public struct ConvergenceKitSchemaUpgrade: Sendable, Equatable {
    public let kitID: String
    public let storedVersion: Int
    public let reachedVersion: Int

    /// The outcome for `kitID`, read at `storedVersion` and left at `reachedVersion`.
    public init(kitID: String, storedVersion: Int, reachedVersion: Int) {
        self.kitID = kitID
        self.storedVersion = storedVersion
        self.reachedVersion = reachedVersion
    }
}
