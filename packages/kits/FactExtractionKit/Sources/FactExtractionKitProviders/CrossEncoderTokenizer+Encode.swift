import Foundation

extension CrossEncoderTokenizer {
    /// `text`'s ids with no specials added (a literal special token in the
    /// text is still its id).
    public func encode(_ text: String) -> [Int32] {
        let source = Array(text.unicodeScalars)
        var ids: [Int32] = [], cursor = 0, sectionStart = 0
        while cursor < source.count {
            guard let (scalars, id) = specials.first(where: { source[cursor...].starts(with: $0.0) }) else {
                cursor += 1
                continue
            }
            ids += encodeSection(source[sectionStart..<cursor])
            ids.append(id)
            cursor += scalars.count
            sectionStart = cursor
        }
        return ids + encodeSection(source[sectionStart...])
    }

    /// The pair's ids as HF `tok(premise, claim, truncation='only_first',
    /// max_length=maxTokens)` gives them: `[CLS]` premise `[SEP]` claim
    /// `[SEP]`, the premise cut from the right until the pair fits. A claim
    /// that leaves no premise token (`CrossEncoderJudgeText.lengthRefusal`)
    /// is refused before this is called.
    public func pairIDs(_ premise: String, _ claim: String, maxTokens: Int) -> [Int32] {
        pairIDs(premise: encode(premise), claim: encode(claim), maxTokens: maxTokens)
    }

    func pairIDs(premise: [Int32], claim: [Int32], maxTokens: Int) -> [Int32] {
        let kept = premise.prefix(max(0, maxTokens - CrossEncoderJudgeText.pairSpecials - claim.count))
        return [cls] + kept + [sep] + claim + [sep]
    }

    /// One section between added tokens: normalized, then Metaspace, then
    /// Unigram per piece.
    private func encodeSection(_ section: ArraySlice<Unicode.Scalar>) -> [Int32] {
        var scalars = Self.normalize(section).map { $0 == " " ? Self.marker : $0 }
        guard let first = scalars.first else { return [] }
        if first != Self.marker { scalars.insert(Self.marker, at: 0) }
        var ids: [Int32] = [], piece: [UInt8] = []
        for scalar in scalars {
            if scalar == Self.marker, !piece.isEmpty {
                ids += segment(piece)
                piece.removeAll(keepingCapacity: true)
            }
            piece.append(contentsOf: scalar.utf8)
        }
        return ids + segment(piece)
    }

    /// The file's normalizer: the Replace regex `\s{2,}|[\n\r\t]` (Oniguruma's
    /// Unicode `\s`, the White_Space property) to " ", then NFC, then the
    /// trailing White_Space stripped (Rust's `char::is_whitespace`).
    private static func normalize(_ section: ArraySlice<Unicode.Scalar>) -> [Unicode.Scalar] {
        var replaced = String.UnicodeScalarView()
        var index = section.startIndex
        while index < section.endIndex {
            let run = section[index...].prefix { $0.properties.isWhitespace }.count
            if run >= 2 {
                replaced.append(" ")
                index += run
            } else {
                replaced.append("\n\r\t".unicodeScalars.contains(section[index]) ? " " : section[index])
                index += 1
            }
        }
        var nfc = Array(String(replaced).precomposedStringWithCanonicalMapping.unicodeScalars)
        while nfc.last?.properties.isWhitespace == true { nfc.removeLast() }
        return nfc
    }

    /// Unigram Viterbi over `bytes` (one Metaspace piece, UTF-8), as
    /// tokenizers' `encode_optimized`: a scalar no vocab piece covers alone is
    /// an unknown piece, and adjacent unknown pieces fuse into one `unk_id`.
    private func segment(_ bytes: [UInt8]) -> [Int32] {
        let count = bytes.count
        var best = [Double](repeating: -.infinity, count: count + 1)
        var starts = [Int](repeating: -1, count: count + 1)
        var ids = [Int32](repeating: unkID, count: count + 1)
        best[0] = 0
        var start = 0
        while start < count {
            let byte = bytes[start]
            let scalarLength = byte < 0x80 ? 1 : byte < 0xe0 ? 2 : byte < 0xf0 ? 3 : 4
            var node = 0, end = start, hasScalar = false
            while end < count, let next = edges[UInt64(node) << 8 | UInt64(bytes[end])] {
                node = next
                end += 1
                let id = terminal[node]
                guard id >= 0 else { continue }
                let score = best[start] + scores[Int(id)]
                if starts[end] < 0 || score > best[end] { best[end] = score; starts[end] = start; ids[end] = id }
                if end - start == scalarLength { hasScalar = true }
            }
            if !hasScalar {
                let end = start + scalarLength, score = best[start] + unknownScore
                if starts[end] < 0 || score > best[end] { best[end] = score; starts[end] = start; ids[end] = unkID }
            }
            start += scalarLength
        }
        var reversed: [Int32] = [], end = count
        while end > 0 {
            let id = ids[end]
            if id != unkID || reversed.last != unkID { reversed.append(id) }
            end = starts[end]
        }
        return reversed.reversed()
    }
}
