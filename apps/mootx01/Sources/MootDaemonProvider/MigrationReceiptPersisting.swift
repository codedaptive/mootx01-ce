/// The durable receipt persistence seam. The migrator depends on this
/// protocol, not the concrete store, for two reasons: the receipt IS an
/// authority (its ordering is the crash-safety contract), and every
/// durable boundary must be independently fault-injectable — including the
/// FINALIZE write that lands after the atomic rename, which no filesystem
/// fake can reach.
public protocol MigrationReceiptPersisting: Sendable {
    /// Load the durable receipt, or `nil` when genuinely absent. Fail-closed
    /// on any other fault.
    func load() throws -> MigrationReceipt?
    /// Durably persist `receipt`, serialized under the held provider lock.
    func write(_ receipt: MigrationReceipt, lockProof: ProviderLockProof) throws
}
