import Foundation

/// Byte-level BPE tokenizer for the classifier's HF `tokenizer.json`
/// (ModernBERT).
///
/// Added tokens are split out the way HF `AddedVocabulary` does it: first the
/// tokens with `normalized: false` over the whole text, then those with
/// `normalized: true` over what is left; within each pass the leftmost match
/// wins and, at one position, the longest. Matching compares Unicode scalars,
/// so a combining mark after a token does not hide it. `lstrip` / `rstrip`
/// tokens absorb the whitespace (Unicode White_Space) on that side.
/// `single_word` is not modelled; the file sets it to false on every added token.
///
/// The file's normalizer (none or NFC) runs where HF runs it: on the text left
/// after the first pass, before the second.
final class LatticeTokenizer: Sendable {
    struct AddedToken: Sendable {
        let token: String; let scalars: [Unicode.Scalar]; let id: Int32
        let lstrip: Bool; let rstrip: Bool; let normalized: Bool
    }
    let vocab: [String: Int32]
    let mergeRanks: [String: Int]
    let specials: [AddedToken]
    /// NFC between the passes, when the file's normalizer is NFC.
    let normalizesToNFC: Bool
    let pretokenizer: NSRegularExpression
    let byteToCharacter: [UInt8: Character]

    enum TokenizerError: Error, CustomStringConvertible {
        case unreadable(String)
        case malformed(String)

        var description: String {
            switch self {
            case .unreadable(let path): "cannot read tokenizer at \(path)"
            case .malformed(let reason): "malformed tokenizer: \(reason)"
            }
        }
    }

    init(tokenizerJSON url: URL) throws {
        guard let data = try? Data(contentsOf: url) else {
            throw TokenizerError.unreadable(url.path)
        }
        guard let root = try JSONSerialization.jsonObject(with: data) as? [String: Any],
              let model = root["model"] as? [String: Any],
              let rawVocabulary = model["vocab"] as? [String: Any] else {
            throw TokenizerError.malformed("missing model.vocab")
        }

        switch root["normalizer"] {
        case nil, is NSNull: normalizesToNFC = false
        case let normalizer as [String: Any] where normalizer["type"] as? String == "NFC": normalizesToNFC = true
        default: throw TokenizerError.malformed("unsupported normalizer")
        }

        // Ids come from the file, so each is checked, never narrowed blindly: a
        // negative id, one outside Int32 or one two tokens share is a malformed file.
        var vocabulary: [String: Int32] = [:]
        for (token, rawID) in rawVocabulary {
            guard let raw = rawID as? Int else { continue }
            guard let id = Int32(exactly: raw), id >= 0 else { throw TokenizerError.malformed("vocab id \(raw) is out of range") }
            vocabulary[token] = id
        }
        guard !vocabulary.isEmpty else {
            throw TokenizerError.malformed("empty model.vocab")
        }
        vocab = vocabulary

        var seen = Set<Int32>()
        for id in vocabulary.values {
            guard seen.insert(id).inserted else { throw TokenizerError.malformed("vocab id \(id) is shared") }
        }
        var addedTokens: [AddedToken] = []
        if let added = root["added_tokens"] as? [[String: Any]] {
            for row in added {
                guard let token = row["content"] as? String, !token.isEmpty,
                      let rawID = row["id"] as? Int else { continue }
                guard let id = Int32(exactly: rawID), id >= 0 else { throw TokenizerError.malformed("added token id \(rawID) is out of range") }
                addedTokens.append(AddedToken(token: token, scalars: Array(token.unicodeScalars), id: id,
                    lstrip: row["lstrip"] as? Bool ?? false, rstrip: row["rstrip"] as? Bool ?? false,
                    normalized: row["normalized"] as? Bool ?? false))
            }
        }
        specials = addedTokens

        var ranks: [String: Int] = [:]
        if let merges = model["merges"] as? [String] {
            for (rank, merge) in merges.enumerated() { ranks[merge] = rank }
        } else if let merges = model["merges"] as? [[String]] {
            for (rank, merge) in merges.enumerated() where merge.count == 2 {
                ranks["\(merge[0]) \(merge[1])"] = rank
            }
        } else {
            throw TokenizerError.malformed("missing model.merges")
        }
        mergeRanks = ranks

        pretokenizer = try NSRegularExpression(
            pattern: "'s|'t|'re|'ve|'m|'ll|'d| ?\\p{L}+| ?\\p{N}+| ?[^\\s\\p{L}\\p{N}]+|\\s+(?!\\S)|\\s+")

        // GPT-2's byte-to-unicode table: printable bytes map to themselves, the
        // rest to code points from 256 up, in byte order.
        let printable = Set(Array(33...126) + Array(161...172) + Array(174...255))
        var forward: [UInt8: Character] = [:]
        var extra = 0
        for byte in 0...255 {
            let scalarValue: Int
            if printable.contains(byte) {
                scalarValue = byte
            } else {
                scalarValue = 256 + extra
                extra += 1
            }
            forward[UInt8(byte)] = Character(UnicodeScalar(scalarValue)!)
        }
        byteToCharacter = forward
    }

    func encode(_ text: String) -> [Int32] {
        var pieces: [(scalars: ArraySlice<Unicode.Scalar>, id: Int32?)] = [(ArraySlice(Array(text.unicodeScalars)), nil)]
        for normalized in [false, true] {
            if normalized && normalizesToNFC {
                pieces = pieces.map { piece in piece.id != nil ? piece
                    : (ArraySlice(Array(String(String.UnicodeScalarView(piece.scalars)).precomposedStringWithCanonicalMapping.unicodeScalars)), nil) }
            }
            let pass = specials.filter { $0.normalized == normalized }
            pieces = pieces.flatMap { piece in piece.id != nil ? [piece] : split(piece.scalars, on: pass) }
        }
        var ids: [Int32] = []
        for (scalars, specialID) in pieces {
            if let specialID {
                ids.append(specialID)
                continue
            }
            guard !scalars.isEmpty else { continue }
            let segment = String(String.UnicodeScalarView(scalars))
            let bridged = segment as NSString
            for match in pretokenizer.matches(
                in: segment, range: NSRange(location: 0, length: bridged.length)) {
                ids.append(contentsOf: bpe(bridged.substring(with: match.range)))
            }
        }
        return ids
    }
}
