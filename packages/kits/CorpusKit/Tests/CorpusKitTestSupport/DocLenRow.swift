package struct DocLenRow: Comparable, Sendable, CustomStringConvertible {
    let itemID: String
    let length: Int64
    package init(_ itemID: String, _ length: Int64) {
        self.itemID = itemID; self.length = length
    }
    package static func < (a: Self, b: Self) -> Bool {
        (a.itemID, a.length) < (b.itemID, b.length)
    }
    package var description: String { "(\(itemID),\(length))" }
}
