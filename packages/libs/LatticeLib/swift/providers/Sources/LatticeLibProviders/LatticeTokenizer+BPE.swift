extension LatticeTokenizer {
    private struct Pair: Hashable {
        let left: Int
        let right: Int
    }

    /// Byte-pair encodes one pretokenized piece: its UTF-8 bytes as byte-level
    /// symbols, then the lowest-ranked adjacent merge applied everywhere until
    /// none applies. Symbols are interned so pairs compare as integers.
    func bpe(_ piece: String) -> [Int32] {
        var names: [String] = []
        var identifiers: [String: Int] = [:]
        func intern(_ name: String) -> Int {
            if let existing = identifiers[name] { return existing }
            let id = names.count
            names.append(name)
            identifiers[name] = id
            return id
        }

        var symbols = piece.utf8.map { intern(String(byteToCharacter[$0]!)) }
        guard symbols.count > 1 else {
            return symbols.compactMap { vocab[names[$0]] }
        }
        var rankCache: [Pair: Int?] = [:]
        func rank(_ pair: Pair) -> Int? {
            if let cached = rankCache[pair] { return cached }
            let value = mergeRanks["\(names[pair.left]) \(names[pair.right])"]
            rankCache[pair] = value
            return value
        }

        while symbols.count > 1 {
            var bestRank = Int.max
            var bestPair: Pair?
            for index in 0..<(symbols.count - 1) {
                let pair = Pair(left: symbols[index], right: symbols[index + 1])
                if let candidateRank = rank(pair), candidateRank < bestRank {
                    bestRank = candidateRank
                    bestPair = pair
                }
            }
            guard let bestPair else { break }
            let merged = intern(names[bestPair.left] + names[bestPair.right])
            var next: [Int] = []
            var index = 0
            while index < symbols.count {
                if index + 1 < symbols.count,
                   symbols[index] == bestPair.left,
                   symbols[index + 1] == bestPair.right {
                    next.append(merged)
                    index += 2
                } else {
                    next.append(symbols[index])
                    index += 1
                }
            }
            symbols = next
        }
        return symbols.compactMap { vocab[names[$0]] }
    }
}
