import Foundation

/// One source change for `WingLexiconStore.foldMutations`: the source id the
/// canonical writer changed, the document it held before (if it was admitted
/// to this wing) and the document it holds now (if it is admitted to this wing).
public struct WingLexiconChange: Sendable, Equatable {
    public let sourceID: String
    public let previous: WingLexiconDocument?
    public let current: WingLexiconDocument?
    public init(sourceID: String, previous: WingLexiconDocument?, current: WingLexiconDocument?) {
        self.sourceID = sourceID; self.previous = previous; self.current = current
    }
}
