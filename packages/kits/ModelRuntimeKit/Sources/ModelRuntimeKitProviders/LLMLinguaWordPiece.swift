import ContextDistillLib
import Foundation
import ModelRuntimeKit

/// Byte-exact multilingual cased BERT WordPiece with source-coordinate tracking.
public struct LLMLinguaWordPiece: Sendable {
    private let vocabulary: [Data: Int32]
    /// Loads the mBERT vocabulary at `vocabularyURL`. A `.json` file must be a Hugging Face tokenizer
    /// whose `model` is a `WordPiece` model with a `vocab` object of token-to-ID entries, and each ID
    /// must be a number whose integer value fits `Int32`. Any other file is read as plain text, one
    /// token per line, and a token's ID is its zero-based line number. A repeated token, a JSON file
    /// that is not a WordPiece model, or a vocabulary without `[UNK]` (100), `[CLS]` (101) and `[SEP]`
    /// (102) throws `RuntimeFailure.assetMismatch`. File read and JSON parse errors are thrown as they occur.
    public init(vocabularyURL: URL) throws {
        if vocabularyURL.pathExtension == "json" {
            guard let root = try JSONSerialization.jsonObject(with: Data(contentsOf: vocabularyURL)) as? [String: Any],
                  let model = root["model"] as? [String: Any], model["type"] as? String == "WordPiece",
                  let vocab = model["vocab"] as? NSDictionary else { throw RuntimeFailure.assetMismatch }
            // Keep NSString keys until conversion to bytes. Bridging the vocabulary
            // to [String: Int] would merge canonically equivalent but distinct IDs.
            var entries: [Data: Int32] = [:]
            for (key, value) in vocab {
                guard let token = key as? NSString, let number = value as? NSNumber,
                      let id = Int32(exactly: number.int64Value),
                      entries.updateValue(id, forKey: Data((token as String).utf8)) == nil else {
                    throw RuntimeFailure.assetMismatch
                }
            }
            vocabulary = entries
        } else {
            var lines = try String(contentsOf: vocabularyURL, encoding: .utf8).components(separatedBy: "\n")
            if lines.last == "" { lines.removeLast() }
            var entries: [Data: Int32] = [:]
            for (index, line) in lines.enumerated() {
                guard entries.updateValue(Int32(index), forKey: Data(line.utf8)) == nil else { throw RuntimeFailure.assetMismatch }
            }
            vocabulary = entries
        }
        guard vocabulary[Data("[CLS]".utf8)] == 101, vocabulary[Data("[SEP]".utf8)] == 102,
              vocabulary[Data("[UNK]".utf8)] == 100 else { throw RuntimeFailure.assetMismatch }
    }
    private static func chinese(_ c: Unicode.Scalar) -> Bool {
        let n = c.value
        return (0x4E00...0x9FFF).contains(n) || (0x3400...0x4DBF).contains(n)
            || (0x20000...0x2A6DF).contains(n) || (0x2A700...0x2B73F).contains(n)
            || (0x2B740...0x2B81F).contains(n) || (0x2B820...0x2CEAF).contains(n)
            || (0xF900...0xFAFF).contains(n) || (0x2F800...0x2FA1F).contains(n)
    }
    private static func punctuation(_ c: Unicode.Scalar) -> Bool {
        let n = c.value
        return (33...47).contains(n) || (58...64).contains(n) || (91...96).contains(n)
            || (123...126).contains(n) || CharacterSet.punctuationCharacters.contains(c)
    }
    /// Encodes `text` with no added tokens and returns the `ids` and `spans` of
    /// `encodeDetailed(_:addedTokens:)`, without its `tokens`. `ids` carries the [CLS] and [SEP] boundary
    /// IDs around the content IDs, and `spans` address the content tokens by scalar and UTF-8 byte offset
    /// in `text`. No input makes this throw.
    public func encode(_ text: String) throws -> (ids: [Int32], spans: [EvidenceSpan]) {
        let result = try encodeDetailed(text)
        return (result.ids, result.spans)
    }
    /// Encodes `text` into mBERT WordPiece IDs with source offsets. Whitespace, each punctuation mark and
    /// each CJK ideograph separate words. NUL, U+FFFD and control characters other than tab, newline and
    /// carriage return are skipped when matching, and spans still address the original text. A word of
    /// more than 100 Unicode scalars, or one the vocabulary cannot cover piece by piece, becomes one
    /// `[UNK]` (100). The spellings `[PAD]`, `[UNK]`, `[CLS]`, `[SEP]`, `[MASK]` and the keys of
    /// `addedTokens` are matched literally where a token starts, when an ID exists for them: the
    /// `addedTokens` value, else the vocabulary entry. An `addedTokens` value is emitted without a range check.
    /// `ids` carries the [CLS] and [SEP] boundary IDs around the content IDs; `spans` and `tokens` cover the
    /// content tokens only. No input makes this throw.
    public func encodeDetailed(_ text: String, addedTokens: [String: Int32] = [:]) throws -> (ids: [Int32], spans: [EvidenceSpan], tokens: [String]) {
        let source = Array(text.unicodeScalars)
        var byteOffsets = [Int](repeating: 0, count: source.count + 1)
        for i in source.indices { byteOffsets[i + 1] = byteOffsets[i] + source[i].utf8.count }
        // BertNormalizer clean_text removes controls while retaining offsets to the original input.
        let indices = source.indices.filter { i in
            let c = source[i]
            return c.value != 0 && c.value != 0xFFFD && (!CharacterSet.controlCharacters.contains(c)
                || c == "\t" || c == "\n" || c == "\r")
        }
        let chars = indices.map { source[$0] }
        var ids: [Int32] = [101], spans: [EvidenceSpan] = [], tokens: [String] = []
        func append(_ id: Int32, _ token: String, _ start: Int, _ end: Int) {
            let a = indices[start], b = indices[end - 1] + 1
            ids.append(id); tokens.append(token)
            spans.append(.init(startScalar: a, endScalar: b, startUTF8Byte: byteOffsets[a], endUTF8Byte: byteOffsets[b]))
        }
        var cursor = 0
        let special = ["[PAD]", "[UNK]", "[CLS]", "[SEP]", "[MASK]"] + addedTokens.keys.sorted()
        while cursor < chars.count {
            if CharacterSet.whitespacesAndNewlines.contains(chars[cursor]) { cursor += 1; continue }
            if let match = special.first(where: { token in
                let scalars = Array(token.unicodeScalars)
                return cursor + scalars.count <= chars.count && Array(chars[cursor..<cursor + scalars.count]) == scalars
            }), let id = addedTokens[match] ?? vocabulary[Data(match.utf8)] {
                let end = cursor + match.unicodeScalars.count
                append(id, match, cursor, end); cursor = end; continue
            }
            let start = cursor
            if Self.punctuation(chars[cursor]) || Self.chinese(chars[cursor]) { cursor += 1 }
            else {
                while cursor < chars.count, !CharacterSet.whitespacesAndNewlines.contains(chars[cursor]),
                      !Self.punctuation(chars[cursor]), !Self.chinese(chars[cursor]) { cursor += 1 }
            }
            // WordPiece's whole-word rule: a word of more than 100 Unicode scalars becomes one [UNK]. The limit matches
            // the tokenizers WordPiece default (max_input_chars_per_word = 100). It is separate from the alias count.
            if cursor - start > 100 { append(100, "[UNK]", start, cursor); continue }
            var position = start, pieces: [(Int32, String, Int, Int)] = []
            while position < cursor {
                var found: (Int32, String, Int)?
                for end in stride(from: cursor, through: position + 1, by: -1) {
                    let body = String(String.UnicodeScalarView(chars[position..<end]))
                    let token = position == start ? body : "##" + body
                    if let id = vocabulary[Data(token.utf8)] { found = (id, token, end); break }
                }
                guard let found else { pieces = [(100, "[UNK]", start, cursor)]; break }
                pieces.append((found.0, found.1, position, found.2)); position = found.2
            }
            for piece in pieces { append(piece.0, piece.1, piece.2, piece.3) }
        }
        ids.append(102)
        return (ids, spans, tokens)
    }
}
