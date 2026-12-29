// WordPieceTokenizer.swift
//
// BERT uncased WordPiece over a vendored `vocab.txt`, the tokenizer the
// MiniLM family (and every other BERT-vocabulary encoder) expects. Emits
// `[CLS] … [SEP]` and truncates to the model's maximum sequence.
//
// Behaviour matches the reference BERT pipeline, the HF `tokenizers` crate's
// BertNormalizer + BertPreTokenizer + WordPiece that the models were trained
// with, step for step and in the crate's order:
//   1. clean: drop U+0000, U+FFFD and every control scalar (general category
//      Cc, Cf or Co, except tab, newline and carriage return); map every
//      whitespace scalar (tab, newline, CR, and White_Space) to a space.
//      Control is tested first, so a Cc scalar that is also White_Space
//      (U+000B, U+000C, U+0085) is dropped, not split on.
//   2. surround each CJK ideograph with spaces;
//   3. strip accents: NFD, then drop nonspacing marks (Mn);
//   4. lowercase with the full per-scalar mapping (no final-sigma context);
//   5. split on whitespace and isolate each punctuation scalar (ASCII
//      punctuation, or general category P*) as its own token;
//   6. WordPiece: greedy longest match with the `##` continuation prefix,
//      `[UNK]` for any word that does not decompose or is longer than
//      `maxWordLength` scalars.
// The crate reads the Cc/Cf/Co, Mn and P* categories from Unicode 9.0 tables
// (`unicode_categories` 0.1.1), so a scalar assigned after Unicode 9.0 is in
// none of them there; `referenceCategory` applies the same cut here. Pinned
// against the crate by Tests/Conformance/wordpiece_reference_v1.json, which the
// Swift and Rust tests both assert.
//
// There is no added-token matching: a literal special token in the raw text
// ("[CLS]", "[SEP]", "[MASK]", "[PAD]", "[UNK]") is ordinary input and
// tokenizes as `[`, the word, `]`, so user text can never inject a special id
// (a `[SEP]` inside a cross-encoder query, say). The crate would lift such text
// out as its special id; the reference vector and the Rust product loaders run
// it with `encode_special_tokens` on, so it reads the text the same way.
//
// Both ports check the same `vocab.txt` digest (`EncoderModelSpec.tokenizerHash`),
// so a vocabulary swap is caught before any span is encoded.
//
// `tokenizePair` is the cross-encoder form: `[CLS] query [SEP] span [SEP]`
// with segment ids 0 / 1 and longest-first truncation, the shape a BERT
// sequence classifier was trained on.

import Foundation
import CorpusKit

/// BERT uncased WordPiece tokenizer over a `vocab.txt` vocabulary.
public struct WordPieceTokenizer: Tokenizer {
    public let vocabID: String
    public let maxTokens: Int
    public let padTokenID: Int32
    public let unknownTokenID: Int32
    /// `[CLS]` id, emitted first.
    public let classTokenID: Int32
    /// `[SEP]` id, emitted last.
    public let separatorTokenID: Int32

    /// Reference WordpieceTokenizer limit: a longer word is `[UNK]` outright.
    public static let maxWordLength = 100

    private let vocabulary: [String: Int32]

    /// Build from the vocabulary lines (one piece per line, id = line index).
    ///
    /// - Throws: `CorpusKitError.tokenizerUnavailable` when any of the four
    ///   special tokens is absent: a vocabulary without them is not a BERT
    ///   vocabulary and no model in the registry could consume its ids.
    public init(vocabularyLines: [String], vocabID: String, maxTokens: Int) throws {
        var table: [String: Int32] = [:]
        table.reserveCapacity(vocabularyLines.count)
        for (index, line) in vocabularyLines.enumerated() {
            // Trailing newline / CR artefacts are not part of the piece.
            let piece = line.trimmingCharacters(in: .newlines)
            if piece.isEmpty { continue }
            if table[piece] == nil { table[piece] = Int32(index) }
        }
        guard let pad = table["[PAD]"], let unk = table["[UNK]"],
              let cls = table["[CLS]"], let sep = table["[SEP]"] else {
            throw CorpusKitError.tokenizerUnavailable(
                "\(vocabID): vocab.txt lacks one of [PAD] [UNK] [CLS] [SEP]")
        }
        self.vocabulary = table
        self.vocabID = vocabID
        self.maxTokens = maxTokens
        self.padTokenID = pad
        self.unknownTokenID = unk
        self.classTokenID = cls
        self.separatorTokenID = sep
    }

    /// Build from a `vocab.txt` file on disk.
    public init(contentsOf url: URL, vocabID: String, maxTokens: Int) throws {
        let text: String
        do {
            text = try String(contentsOf: url, encoding: .utf8)
        } catch {
            throw CorpusKitError.tokenizerUnavailable("\(vocabID): \(url.path): \(error)")
        }
        try self.init(
            vocabularyLines: text.split(separator: "\n", omittingEmptySubsequences: false).map(String.init),
            vocabID: vocabID, maxTokens: maxTokens)
    }

    // MARK: - WordPiece

    /// Greedy longest-match over scalars; `##` prefixes every piece after
    /// the first. A word with no decomposition, or longer than
    /// `maxWordLength` scalars, is one `[UNK]`.
    func wordPieces(_ word: String) -> [Int32] {
        let scalars = Array(word.unicodeScalars)
        guard !scalars.isEmpty else { return [] }
        guard scalars.count <= Self.maxWordLength else { return [unknownTokenID] }
        var pieces: [Int32] = []
        var start = 0
        while start < scalars.count {
            var end = scalars.count
            var found: Int32? = nil
            while start < end {
                var candidate = String(String.UnicodeScalarView(scalars[start..<end]))
                if start > 0 { candidate = "##" + candidate }
                if let id = vocabulary[candidate] { found = id; break }
                end -= 1
            }
            guard let id = found else { return [unknownTokenID] }
            pieces.append(id)
            start = end
        }
        return pieces
    }
}
