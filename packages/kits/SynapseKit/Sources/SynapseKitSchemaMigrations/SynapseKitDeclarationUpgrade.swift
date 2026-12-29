public struct SynapseKitDeclarationUpgrade: Sendable, Equatable {
    public let kitID: String
    public let storedVersion: Int
    public let reachedVersion: Int

    public init(kitID: String, storedVersion: Int, reachedVersion: Int) {
        self.kitID = kitID
        self.storedVersion = storedVersion
        self.reachedVersion = reachedVersion
    }
}
