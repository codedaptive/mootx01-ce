// Kept whole past 150 lines: its members use the tokenizer's private state.
import Foundation
import ContextDistillLib

/// Native implementation of the deployed XLM-R Hugging Face pipeline: precompiled
/// SentencePiece normalization, WhitespaceSplit, Metaspace and Unigram Viterbi.
/// Offsets cover original source scalars, including characters consumed by a
/// normalization rewrite. They intentionally retain more source than HF's
/// alignment for contractions (e.g. an accent composed into its preceding letter).
public struct LLMLinguaXLMTokenizer: Sendable {
    private struct VocabularyEntry: Decodable {
        let piece: String
        let score: Double
        init(from decoder: any Decoder) throws {
            var c = try decoder.unkeyedContainer()
            piece = try c.decode(String.self); score = try c.decode(Double.self)
        }
    }
    private struct Asset: Decodable {
        struct Model: Decodable { let type: String; let unk_id: Int; let vocab: [VocabularyEntry]; let byte_fallback: Bool }
        struct Normalizer: Decodable { let type: String; let precompiled_charsmap: String }
        let model: Model
        let normalizer: Normalizer
    }
    private struct MappedScalar {
        let scalar: Unicode.Scalar
        var start: Int
        var end: Int
    }
    private struct Piece { let id: Int32; var start: Int; var end: Int }
    private let edges: [UInt64: Int]
    private let terminal: [Int32]
    private let scores: [Double]
    private let unknownScore: Double
    private let normalizerTrie: [UInt32]
    private let normalizerStrings: [UInt8]
    private static let specials: [(String, Int32)] = [("<s>", 0), ("<pad>", 1), ("</s>", 2), ("<unk>", 3), ("<mask>", 250001)]

    public init(tokenizerURL: URL) throws {
        let data = try Data(contentsOf: tokenizerURL)
        let asset = try JSONDecoder().decode(Asset.self, from: data)
        guard asset.model.type == "Unigram", asset.model.unk_id == 3,
              asset.model.vocab.count == 250002, !asset.model.byte_fallback,
              asset.normalizer.type == "Precompiled",
              let mapData = Data(base64Encoded: asset.normalizer.precompiled_charsmap),
              mapData.base64EncodedString() == asset.normalizer.precompiled_charsmap else {
            throw TokenizerError.invalidAsset("Expected the XLM-R 250002 Unigram/precompiled asset")
        }
        guard let json = try JSONSerialization.jsonObject(with: data) as? [String: Any],
              let pre = json["pre_tokenizer"] as? [String: Any], pre["type"] as? String == "Sequence",
              let steps = pre["pretokenizers"] as? [[String: Any]], steps.count == 2,
              steps[0]["type"] as? String == "WhitespaceSplit",
              steps[1]["type"] as? String == "Metaspace", steps[1]["replacement"] as? String == "▁",
              steps[1]["prepend_scheme"] as? String == "always",
              steps[1]["add_prefix_space"] == nil || steps[1]["add_prefix_space"] as? Bool == true,
              json["truncation"] is NSNull, json["padding"] is NSNull else {
            throw TokenizerError.invalidAsset("Unsupported pre-tokenization, truncation or padding")
        }
        guard let added = json["added_tokens"] as? [[String: Any]], added.count == Self.specials.count,
              let post = json["post_processor"] as? [String: Any], post["type"] as? String == "TemplateProcessing",
              let single = post["single"] as? [[String: Any]], single.count == 3,
              (single[0]["SpecialToken"] as? [String: Any])?["id"] as? String == "<s>",
              (single[1]["Sequence"] as? [String: Any])?["id"] as? String == "A",
              (single[2]["SpecialToken"] as? [String: Any])?["id"] as? String == "</s>" else {
            throw TokenizerError.invalidAsset("Unsupported added tokens or post-processor")
        }
        for (piece, id) in Self.specials {
            guard let token = added.first(where: { $0["content"] as? String == piece }),
                  token["id"] as? Int == Int(id), token["single_word"] as? Bool == false,
                  token["normalized"] as? Bool == false, token["special"] as? Bool == true,
                  token["lstrip"] as? Bool == (id == 250001), token["rstrip"] as? Bool == false else {
                throw TokenizerError.invalidAsset("Unsupported added-token behavior for \(piece)")
            }
        }
        for (piece, id) in Self.specials where asset.model.vocab[Int(id)].piece != piece {
            throw TokenizerError.invalidAsset("Unexpected special token \(piece)")
        }
        let bytes = Array(mapData)
        func uint32(_ i: Int) -> UInt32 {
            UInt32(bytes[i]) | UInt32(bytes[i + 1]) << 8 | UInt32(bytes[i + 2]) << 16 | UInt32(bytes[i + 3]) << 24
        }
        guard bytes.count >= 8 else { throw TokenizerError.invalidAsset("Truncated charsmap") }
        let trieBytes = Int(uint32(0))
        guard trieBytes >= 4, trieBytes % 4 == 0, trieBytes <= bytes.count - 5 else {
            throw TokenizerError.invalidAsset("Invalid charsmap trie length")
        }
        normalizerTrie = stride(from: 4, to: 4 + trieBytes, by: 4).map(uint32)
        normalizerStrings = Array(bytes[(4 + trieBytes)...])
        guard normalizerStrings.last == 0, String(bytes: normalizerStrings, encoding: .utf8) != nil else {
            throw TokenizerError.invalidAsset("Invalid charsmap replacement text")
        }
        var edges: [UInt64: Int] = [:]
        edges.reserveCapacity(800_000)
        var terminal: [Int32] = [-1]
        terminal.reserveCapacity(800_000)
        for (id, entry) in asset.model.vocab.enumerated() {
            guard entry.score.isFinite, !entry.piece.isEmpty else {
                throw TokenizerError.invalidAsset("Invalid Unigram vocabulary")
            }
            var node = 0
            for byte in entry.piece.utf8 {
                let key = UInt64(node) << 8 | UInt64(byte)
                if let next = edges[key] { node = next }
                else {
                    let next = terminal.count
                    edges[key] = next; terminal.append(-1); node = next
                }
            }
            terminal[node] = Int32(id)
        }
        self.edges = edges; self.terminal = terminal
        scores = asset.model.vocab.map(\.score)
        unknownScore = (scores.min() ?? -100) - 10
    }

    /// IDs include BOS/EOS; spans and token strings address content tokens only.
    public func encode(_ text: String, addedTokens: [String: Int32] = [:]) throws -> (ids: [Int32], spans: [EvidenceSpan], tokens: [String]) {
        guard addedTokens.allSatisfy({ !$0.key.isEmpty && (250002...250101).contains($0.value) }) else {
            throw TokenizerError.invalidAsset("Unsupported LLMLingua added token")
        }
        let specialTokens = (Self.specials + addedTokens.map { ($0.key, $0.value) }).sorted {
            if $0.0.utf8.count != $1.0.utf8.count { return $0.0.utf8.count > $1.0.utf8.count }
            return $0.0 < $1.0
        }
        let specialInitials = Set(specialTokens.compactMap { $0.0.unicodeScalars.first })
        let source = Array(text.unicodeScalars)
        var byteOffsets = [0]
        for scalar in source { byteOffsets.append(byteOffsets.last! + scalar.utf8.count) }
        var ids: [Int32] = [0], spans: [EvidenceSpan] = [], tokens: [String] = []
        func append(_ id: Int32, _ start: Int, _ end: Int, _ token: String) {
            ids.append(id); tokens.append(token)
            spans.append(EvidenceSpan(startScalar: start, endScalar: end,
                                      startUTF8Byte: byteOffsets[start], endUTF8Byte: byteOffsets[end]))
        }
        // Added tokens are extracted before normalization, as in HF AddedVocabulary.
        var cursor = 0, plainStart = 0
        func plain(_ start: Int, _ end: Int) throws {
            guard start < end else { return }
            let original = String(String.UnicodeScalarView(source[start..<end]))
            let mapped = try normalize(original, offset: start)
            var word: [MappedScalar] = []
            func flush() {
                guard !word.isEmpty else { return }
                // Metaspace's prepended marker has the first source scalar's alignment.
                let first = word[0]
                word.insert(MappedScalar(scalar: "▁", start: first.start, end: first.end), at: 0)
                var bytes: [UInt8] = [], mapping: [MappedScalar] = []
                for scalar in word {
                    for byte in scalar.scalar.utf8 { bytes.append(byte); mapping.append(scalar) }
                }
                for p in segment(bytes) {
                    append(p.id, mapping[p.start].start, mapping[p.end - 1].end,
                           String(decoding: bytes[p.start..<p.end], as: UTF8.self))
                }
                word.removeAll(keepingCapacity: true)
            }
            for scalar in mapped {
                if scalar.scalar.properties.isWhitespace { flush() }
                else { word.append(scalar) }
            }
            flush()
        }
        while cursor < source.count {
            var found: (String, Int32, Int)?
            if specialInitials.contains(source[cursor]) {
                for (token, id) in specialTokens {
                    let chars = Array(token.unicodeScalars)
                    if cursor + chars.count <= source.count && source[cursor..<(cursor + chars.count)].elementsEqual(chars) {
                        found = (token, id, chars.count); break
                    }
                }
            }
            if let (_, id, count) = found {
                var start = cursor
                // <mask> has lstrip: its span also takes the whitespace before it, but not past the end of the
                // previous token (`plainStart`), as tokenizers' AddedVocabulary does (`space_leftmost_at_end`).
                if id == 250001 {
                    while start > plainStart && source[start - 1].properties.isWhitespace { start -= 1 }
                }
                try plain(plainStart, start)
                append(id, start, cursor + count, String(String.UnicodeScalarView(source[start..<(cursor + count)])))
                cursor += count; plainStart = cursor
            } else { cursor += 1 }
        }
        try plain(plainStart, source.count)
        ids.append(2)
        return (ids, spans, tokens)
    }

    private func rewrite(_ text: String) throws -> String? {
        func offset(_ unit: UInt32) -> Int { Int(unit >> 10) << Int((unit & 512) >> 6) }
        var node = offset(normalizerTrie[0])
        for byte in text.utf8 {
            if byte == 0 { break }
            node ^= Int(byte)
            guard node < normalizerTrie.count else { throw TokenizerError.invalidAsset("Charsmap edge out of range") }
            let unit = normalizerTrie[node]
            if unit & 0x800000ff != UInt32(byte) { return nil }
            node ^= offset(unit)
            if unit & 256 != 0 {
                guard node < normalizerTrie.count else { throw TokenizerError.invalidAsset("Charsmap leaf out of range") }
                let start = Int(normalizerTrie[node] & 0x7fffffff)
                guard start < normalizerStrings.count else { throw TokenizerError.invalidAsset("Charsmap string out of range") }
                var end = start
                while end < normalizerStrings.count && normalizerStrings[end] != 0 { end += 1 }
                guard let result = String(bytes: normalizerStrings[start..<end], encoding: .utf8) else {
                    throw TokenizerError.invalidAsset("Charsmap invalid UTF-8")
                }
                // spm_precompiled uses the FIRST common-prefix match, not the longest.
                return result
            }
        }
        return nil
    }

    private func normalize(_ text: String, offset: Int) throws -> [MappedScalar] {
        var result: [MappedScalar] = [], position = offset, pendingStart: Int?
        func emit(_ replacement: String, count: Int) {
            let start = pendingStart ?? position, end = position + count
            if replacement.isEmpty {
                if result.isEmpty { pendingStart = start }
                else { result[result.count - 1].end = end }
            } else {
                // Share the complete original rewrite interval across expansions.
                for scalar in replacement.unicodeScalars {
                    result.append(MappedScalar(scalar: scalar, start: start, end: end))
                }
                pendingStart = nil
            }
            position = end
        }
        for grapheme in text {
            let chunk = String(grapheme)
            if chunk.utf8.count < 6, let replacement = try rewrite(chunk) {
                emit(replacement, count: chunk.unicodeScalars.count)
            } else {
                for scalar in chunk.unicodeScalars {
                    let chunk = String(scalar)
                    emit(try rewrite(chunk) ?? chunk, count: 1)
                }
            }
        }
        return result
    }

    private func segment(_ bytes: [UInt8]) -> [Piece] {
        let count = bytes.count
        var best = [Double](repeating: -.infinity, count: count + 1)
        var starts = [Int](repeating: -1, count: count + 1)
        var ids = [Int32](repeating: 3, count: count + 1)
        best[0] = 0
        var start = 0
        while start < count {
            let byte = bytes[start]
            let scalarLength = byte < 0x80 ? 1 : byte < 0xe0 ? 2 : byte < 0xf0 ? 3 : 4
            var node = 0, end = start, hasScalar = false
            while end < count, let next = edges[UInt64(node) << 8 | UInt64(bytes[end])] {
                node = next; end += 1
                let id = terminal[node]
                if id >= 0 {
                    let score = best[start] + scores[Int(id)]
                    if starts[end] < 0 || score > best[end] { best[end] = score; starts[end] = start; ids[end] = id }
                    if end - start == scalarLength { hasScalar = true }
                }
            }
            if !hasScalar {
                let end = start + scalarLength, score = best[start] + unknownScore
                if starts[end] < 0 || score > best[end] { best[end] = score; starts[end] = start; ids[end] = 3 }
            }
            start += scalarLength
        }
        var reversed: [Piece] = [], end = count
        while end > 0 {
            let start = starts[end], id = ids[end]
            // Adjacent unknown pieces of one segmented word fuse into one piece, as Unigram's fuse_unk does (on by
            // default in tokenizers). `segment` runs per word, so a fused piece never crosses whitespace.
            if id == 3, reversed.last?.id == 3 { reversed[reversed.count - 1].start = start }
            else { reversed.append(Piece(id: id, start: start, end: end)) }
            end = start
        }
        return reversed.reversed()
    }
}
