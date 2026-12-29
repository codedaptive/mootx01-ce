package struct TermFreqRow: Comparable, Sendable, CustomStringConvertible {
    let term: String
    let itemID: String
    let freq: Int64
    package init(_ term: String, _ itemID: String, _ freq: Int64) {
        self.term = term; self.itemID = itemID; self.freq = freq
    }
    package static func < (a: Self, b: Self) -> Bool {
        (a.term, a.itemID, a.freq) < (b.term, b.itemID, b.freq)
    }
    package var description: String { "(\(term),\(itemID),\(freq))" }
}
