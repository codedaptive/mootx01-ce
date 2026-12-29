/// Weighted inverted index with item-id-ordered posting lists.
public struct InvertedIndex: Sendable {

    // MARK: - Internal storage

    /// ordinal → item id: every item in the index, item_id ascending, so an
    /// item's ordinal is its rank in string order. Hits map back through it.
    let itemIDs: [String]
    /// term_id → postings by ordinal (ordinal ascending, i.e. item_id ascending).
    let sortedPostings: [UInt32: [OrdinalPosting]]
    /// term_id → global max impact over all postings. WAND upper bound.
    let globalMaxImpact: [UInt32: Int32]
    /// term_id → block-max array (block_size = invertedIndexBlockSize).
    let blockMaxImpacts: [UInt32: [Int32]]
    /// term_id → block last ordinal (for BMW seek target).
    let blockLastOrdinals: [UInt32: [ItemOrdinal]]

    /// Number of documents in the corpus (used by BM25Weighting at build time;
    /// stored here for completeness and round-trip through InvertedIndexStore).
    public let numDocs: Int

    // MARK: - Construction

    /// Build an inverted index from pre-computed impact postings.
    ///
    /// - Parameters:
    ///   - postings: term_id → list of ImpactPosting. The caller provides impacts
    ///     already quantized (round-half-even at QUANT_SCALE=100). Postings need
    ///     NOT be pre-sorted — this initializer numbers every item by item_id
    ///     ascending and orders each list by that ordinal.
    ///   - numDocs: total document count (stored for persistence round-trip).
    public init(postings: [UInt32: [ImpactPosting]], numDocs: Int) {
        self.numDocs = numDocs

        // Dense ordinals in item_id order: ordinal order IS item_id order, the
        // WAND pivoting invariant and the item_id tie-break.
        var distinct = Set<String>()
        for posts in postings.values { for posting in posts { distinct.insert(posting.itemID) } }
        let itemIDs = distinct.sorted()
        // The BMW skip target is a block's last ordinal + 1, so the largest
        // ordinal must stay below UInt32.max.
        precondition(itemIDs.count < Int(UInt32.max), "InvertedIndex holds at most UInt32.max - 1 items")
        var ordinalOf = [String: ItemOrdinal](minimumCapacity: itemIDs.count)
        for (ordinal, id) in itemIDs.enumerated() { ordinalOf[id] = ItemOrdinal(ordinal) }

        var sorted = [UInt32: [OrdinalPosting]](minimumCapacity: postings.count)
        var maxImpact = [UInt32: Int32](minimumCapacity: postings.count)
        for (term, posts) in postings {
            let s = posts
                .map { OrdinalPosting(ordinal: ordinalOf[$0.itemID]!, impact: $0.impact) }
                .sorted { $0.ordinal < $1.ordinal }
            sorted[term] = s
            maxImpact[term] = s.map(\.impact).max() ?? 0
        }
        self.itemIDs = itemIDs
        self.sortedPostings = sorted
        self.globalMaxImpact = maxImpact
        self.blockMaxImpacts = InvertedIndex.buildBlockMaxImpacts(sorted)
        self.blockLastOrdinals = InvertedIndex.buildBlockLastOrdinals(sorted)
    }

    // MARK: - Block-max structures

    private static func buildBlockMaxImpacts(_ sorted: [UInt32: [OrdinalPosting]]) -> [UInt32: [Int32]] {
        var result = [UInt32: [Int32]](minimumCapacity: sorted.count)
        for (term, posts) in sorted {
            var blocks = [Int32]()
            var i = 0
            while i < posts.count {
                let end = min(i + invertedIndexBlockSize, posts.count)
                let blockMax = posts[i..<end].map(\.impact).max() ?? 0
                blocks.append(blockMax)
                i = end
            }
            result[term] = blocks
        }
        return result
    }

    private static func buildBlockLastOrdinals(_ sorted: [UInt32: [OrdinalPosting]]) -> [UInt32: [ItemOrdinal]] {
        var result = [UInt32: [ItemOrdinal]](minimumCapacity: sorted.count)
        for (term, posts) in sorted {
            var lasts = [ItemOrdinal]()
            var i = 0
            while i < posts.count {
                let end = min(i + invertedIndexBlockSize, posts.count)
                lasts.append(posts[end - 1].ordinal)
                i = end
            }
            result[term] = lasts
        }
        return result
    }
}
