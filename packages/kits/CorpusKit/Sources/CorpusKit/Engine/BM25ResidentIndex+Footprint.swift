extension BM25ResidentIndex {
    static let postingBytes = 12
    static let termBytes = 128
    static let documentBytes = 96

    static func footprint(postings: Int, distinctTerms: Int, documents: Int) -> Int {
        var bytes = 0
        for (count, size) in [(postings, postingBytes), (distinctTerms, termBytes), (documents, documentBytes)] {
            let units = max(0, count)
            guard units <= (Int.max - bytes) / size else { return Int.max }
            bytes += units * size
        }
        return bytes
    }

    var heldFootprint: Int {
        Self.footprint(postings: main.postingCount + overlay.postingCount,
                       distinctTerms: main.lists.count + overlay.postings.count,
                       documents: main.itemIDs.count + overlay.docs.count)
    }
}
