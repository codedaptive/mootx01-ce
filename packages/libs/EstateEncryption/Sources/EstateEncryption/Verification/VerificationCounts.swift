extension EstateEncryptionMigrator {
    /// The four row counts that gate the swap. Drawer, fact, tunnel, and
    /// recall-trace rows are what a user cannot regenerate; if any of them
    /// differs between the original and the encrypted copy, the copy is
    /// wrong and must never be swapped in.
    public struct VerificationCounts: Equatable, Sendable, CustomStringConvertible {
        public let drawers: Int
        public let kgFacts: Int
        public let tunnels: Int
        public let recallTraces: Int

        public var description: String {
            "drawers=\(drawers) kg_facts=\(kgFacts) tunnels=\(tunnels) recall_trace=\(recallTraces)"
        }
    }
}
