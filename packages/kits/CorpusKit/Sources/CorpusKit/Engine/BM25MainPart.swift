struct BM25MainPart: Sendable {
    struct List: Sendable {
        let postings: [OrdinalPosting]
        let blockMaxTF: [Int32]
        let blockMinDL: [Int32]
        let blockLastOrdinals: [ItemOrdinal]
        let termMaxTF: Int32
        let termMinDL: Int32
    }

    let itemIDs: [String]
    let docLengths: [Int32]
    let termCounts: [Int]
    let termMapping: [String: UInt32]
    let lists: [UInt32: List]
    let postingCount: Int
    let numDocs: Int
    let totalLength: Int

    func ordinal(of itemID: String) -> ItemOrdinal? {
        let i = lowerBound(from: 0, count: itemIDs.count) { i in itemIDs[i] >= itemID }
        return i < itemIDs.count && itemIDs[i] == itemID ? ItemOrdinal(exactly: i) : nil
    }

    func contains(_ term: String, at ordinal: ItemOrdinal) -> Bool {
        guard let id = termMapping[term], let posts = lists[id]?.postings else { return false }
        let i = lowerBound(from: 0, count: posts.count) { i in posts[i].ordinal >= ordinal }
        return i < posts.count && posts[i].ordinal == ordinal
    }
}
