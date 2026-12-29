/// BM25 as an impact weighting scheme for `InvertedIndex`.
public enum BM25Weighting {

    // MARK: - Term frequency table

    /// Term → doc_id → frequency table, as consumed by BM25 impact computation.
    public typealias TermFreqTable = [String: [String: Int]]

    // MARK: - Term ID mapping

    /// Convert a TermFreqTable (String term IDs) to UInt32 term IDs with a stable
    /// mapping. Returns the mapping so callers can map query terms to the same IDs.
    public static func buildTermIDMap(
        from table: TermFreqTable
    ) -> (mapping: [String: UInt32], reverseMapping: [UInt32: String]) {
        // Stable assignment: sort terms for reproducibility across runs.
        let sortedTerms = table.keys.sorted()
        var mapping = [String: UInt32](minimumCapacity: sortedTerms.count)
        var reverseMapping = [UInt32: String](minimumCapacity: sortedTerms.count)
        for (idx, term) in sortedTerms.enumerated() {
            let id = UInt32(idx)
            mapping[term] = id
            reverseMapping[id] = term
        }
        return (mapping, reverseMapping)
    }

    // MARK: - Build

    /// Build an `InvertedIndex` from BM25-weighted impacts.
    ///
    /// Float BM25 math is performed once here; the output index is integer-only.
    ///
    /// - Parameters:
    ///   - termFreqs: term → (itemID → term frequency). itemIDs are typically chunk UUID strings.
    ///   - docLengths: itemID → document length in tokens.
    ///   - parameters: BM25 k1, b.
    ///   - termMapping: pre-existing term→UInt32 mapping (or nil to derive one here).
    ///     Pass nil on first build; pass the existing mapping when updating incrementally.
    /// - Returns: Built `InvertedIndex` and the term→UInt32 mapping used.
    public static func build(
        termFreqs: TermFreqTable,
        docLengths: [String: Int],
        parameters: BM25Parameters = BM25Parameters()
    ) -> (index: InvertedIndex, termMapping: [String: UInt32]) {
        let numDocs = docLengths.count
        guard numDocs > 0 else {
            return (InvertedIndex(postings: [:], numDocs: 0), [:])
        }

        // Compute avgdl (average document length).
        let totalLen = docLengths.values.reduce(0, +)
        let avgdl = Double(totalLen) / Double(numDocs)

        // Build term ID mapping (stable sort order).
        let (termMapping, _) = buildTermIDMap(from: termFreqs)

        // Compute per-posting quantized impacts.
        var postings = [UInt32: [ImpactPosting]](minimumCapacity: termFreqs.count)
        for (term, docTFs) in termFreqs {
            guard let termID = termMapping[term] else { continue }
            let idf = Self.idf(numDocs: numDocs, docFreq: docTFs.count)

            var termPostings = [ImpactPosting]()
            termPostings.reserveCapacity(docTFs.count)
            for (itemID, tf) in docTFs {
                let quantizedImpact = impact(termFrequency: tf, docLength: docLengths[itemID] ?? 0,
                                             idf: idf, averageDocLength: avgdl, parameters: parameters)
                termPostings.append(ImpactPosting(itemID: itemID, impact: quantizedImpact))
            }
            postings[termID] = termPostings
        }

        let index = InvertedIndex(postings: postings, numDocs: numDocs)
        return (index, termMapping)
    }

    // MARK: - Query preparation

    /// Prepare a BM25 query: map query term strings to (termID, queryWeight) pairs.
    ///
    /// BM25 query_weight is QUANT_SCALE (100) per term (§2.6: "query_weight(t) = quantize(1.0) = QUANT_SCALE").
    /// Terms not present in the term mapping are silently dropped (not in the index corpus).
    ///
    /// - Parameters:
    ///   - queryTerms: tokenized query term strings.
    ///   - termMapping: the term→UInt32 mapping returned by `build(...)`.
    /// - Returns: array of (termID, queryWeight) ready for `InvertedIndex.topK(query:k:)`.
    public static func queryPairs(
        queryTerms: [String],
        termMapping: [String: UInt32]
    ) -> [(termID: UInt32, queryWeight: Int32)] {
        var result = [(termID: UInt32, queryWeight: Int32)]()
        result.reserveCapacity(queryTerms.count)
        var seen = Set<UInt32>()
        for term in queryTerms {
            guard let termID = termMapping[term], !seen.contains(termID) else { continue }
            seen.insert(termID)
            result.append((termID: termID, queryWeight: invertedIndexQuantScale))
        }
        return result
    }
}
