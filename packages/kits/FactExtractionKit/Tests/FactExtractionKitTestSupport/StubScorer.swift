import FactExtractionKitProviders

public actor StubScorer: GliclassWindowScorer {
    private let logits: [[Float]]
    public private(set) var windows: [GliclassWindow] = []
    public init(logits: [[Float]]) { self.logits = logits }
    public func logits(for window: GliclassWindow) async throws -> [Float] {
        windows.append(window)
        return windows.count <= logits.count ? logits[windows.count - 1]
            : Array(repeating: 0, count: window.labelSpans.count)
    }
    public func unload() async {}
}
