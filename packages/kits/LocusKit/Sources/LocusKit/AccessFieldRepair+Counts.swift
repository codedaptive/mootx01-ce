extension AccessFieldRepair {
    public struct Counts: Sendable, Equatable {
        public var drawers = 0
        public var kgFacts = 0
        public var tunnels = 0
        public var forbiddenCombinations = 0
        public init(drawers: Int = 0, kgFacts: Int = 0, tunnels: Int = 0, forbiddenCombinations: Int = 0) {
            self.drawers = drawers
            self.kgFacts = kgFacts
            self.tunnels = tunnels
            self.forbiddenCombinations = forbiddenCombinations
        }
        public var total: Int { drawers + kgFacts + tunnels }
    }
}
