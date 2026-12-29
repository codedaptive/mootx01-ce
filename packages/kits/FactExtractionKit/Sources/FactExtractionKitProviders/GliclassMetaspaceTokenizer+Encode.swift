import Foundation

extension GliclassMetaspaceTokenizer {
    func encode(_ text: String) -> [Int32] {
        var pieces: [(scalars: ArraySlice<Unicode.Scalar>, id: Int32?)] = [(ArraySlice(Array(text.unicodeScalars)), nil)]
        for normalized in [false, true] {
            if normalized {
                pieces = pieces.map { piece in piece.id != nil ? piece
                    : (ArraySlice(piece.scalars.map { $0 == " " ? Self.replacement : $0 }), nil) }
            }
            let pass = specials.filter { $0.normalized == normalized }
            pieces = pieces.flatMap { piece in piece.id != nil ? [piece] : addedTokenSplit(piece.scalars, on: pass) }
        }
        return pieces.flatMap { piece in piece.id.map { [$0] } ?? words(piece.scalars).flatMap(bpe) }
    }

    private func words(_ piece: ArraySlice<Unicode.Scalar>) -> [[Unicode.Scalar]] {
        guard let first = piece.first else { return [] }
        var words: [[Unicode.Scalar]] = first == Self.replacement ? [] : [[Self.replacement]]
        for scalar in piece {
            if scalar == Self.replacement || words.isEmpty { words.append([scalar]) } else { words[words.count - 1].append(scalar) }
        }
        return words
    }

    private func symbols(_ word: [Unicode.Scalar]) -> [Int32] {
        var symbols: [Int32] = []
        var pendingUnk = false
        for scalar in word {
            let utf8 = Array(String(scalar).utf8)
            if let id = vocab[utf8] {
                if pendingUnk { symbols.append(unkID); pendingUnk = false }
                symbols.append(id)
            } else if let bytes = byteFallback(utf8) {
                symbols.append(contentsOf: bytes)
            } else {
                pendingUnk = true
            }
        }
        if pendingUnk { symbols.append(unkID) }
        return symbols
    }

    private func byteFallback(_ utf8: [UInt8]) -> [Int32]? {
        let ids = utf8.compactMap { byteIDs[Int($0)] }
        return ids.count == utf8.count ? ids : nil
    }

    private func bpe(_ word: [Unicode.Scalar]) -> [Int32] {
        var ids = symbols(word)
        guard ids.count > 1 else { return ids }
        var next = Array(1...ids.count).map { $0 < ids.count ? $0 : -1 }
        var previous = Array(-1..<(ids.count - 1))
        var alive = Array(repeating: true, count: ids.count)
        var queue = MergeQueue()
        for position in 0..<(ids.count - 1) {
            if let merge = merges[Self.key(ids[position], ids[position + 1])] { queue.push(merge, at: position) }
        }
        while let top = queue.pop() {
            let right = next[top.position]
            guard alive[top.position], right != -1,
                  merges[Self.key(ids[top.position], ids[right])]?.id == top.id else { continue }
            ids[top.position] = top.id
            alive[right] = false
            next[top.position] = next[right]
            if next[right] != -1 { previous[next[right]] = top.position }
            if previous[top.position] != -1, let merge = merges[Self.key(ids[previous[top.position]], top.id)] {
                queue.push(merge, at: previous[top.position])
            }
            if next[top.position] != -1, let merge = merges[Self.key(top.id, ids[next[top.position]])] {
                queue.push(merge, at: top.position)
            }
        }
        return ids.indices.filter { alive[$0] }.map { ids[$0] }
    }
}

private struct MergeQueue {
    private var heap: [(rank: Int, position: Int, id: Int32)] = []

    private func before(_ a: Int, _ b: Int) -> Bool {
        (heap[a].rank, heap[a].position) < (heap[b].rank, heap[b].position)
    }

    mutating func push(_ merge: GliclassMetaspaceTokenizer.Merge, at position: Int) {
        heap.append((merge.rank, position, merge.id))
        var child = heap.count - 1
        while child > 0, before(child, (child - 1) / 2) {
            heap.swapAt(child, (child - 1) / 2)
            child = (child - 1) / 2
        }
    }

    mutating func pop() -> (position: Int, id: Int32)? {
        guard let top = heap.first else { return nil }
        heap.swapAt(0, heap.count - 1)
        heap.removeLast()
        var parent = 0
        while true {
            let smallest = [2 * parent + 1, 2 * parent + 2].filter { $0 < heap.count }.min { before($0, $1) } ?? parent
            guard smallest != parent, before(smallest, parent) else { return (top.position, top.id) }
            heap.swapAt(parent, smallest)
            parent = smallest
        }
    }
}
