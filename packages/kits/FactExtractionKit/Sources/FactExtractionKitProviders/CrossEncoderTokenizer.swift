import FactExtractionKit
import Foundation

/// The cross-encoder packages' DeBERTa-v3 tokenizer: the package's
/// `tokenizer.json` encoding as HF `tokenizers` 0.2x
/// `encode(text, add_special_tokens=False)`. The added special tokens are
/// split out of the raw text first; each section between them is normalized
/// (Unicode white-space runs of two or more and each `\n`, `\r`, `\t` to one
/// space, NFC, white space stripped on the right), its spaces become `▁`, a
/// `▁` is prepended unless the section starts with one, it is split before
/// each `▁`, and each piece is segmented by Unigram Viterbi over the vocab
/// scores. An empty section gives no tokens.
///
/// The Unigram part (the byte trie, the Viterbi lattice, the unknown score
/// min score − 10 and the fusing of adjacent unknowns into one) mirrors
/// ModelRuntimeKit's `LLMLinguaXLMTokenizer`, which cannot serve here: its
/// normalizer, pre-tokenizer and pinned XLM-R vocabulary differ.
///
/// Only the file shape the cross-encoder packages carry is accepted
/// (`init(url:)`), so a different pipeline is refused rather than encoded
/// with this one.
public struct CrossEncoderTokenizer: Sendable {
    struct Entry: Decodable {
        let piece: String
        let score: Double
        init(from decoder: any Decoder) throws {
            var container = try decoder.unkeyedContainer()
            piece = try container.decode(String.self)
            score = try container.decode(Double.self)
            guard container.isAtEnd else {
                throw DecodingError.dataCorruptedError(in: container, debugDescription: "a vocab entry is not a [piece, score] pair")
            }
        }
    }
    /// One item of a TemplateProcessing template.
    struct Item: Decodable, Equatable {
        struct Ref: Decodable, Equatable { let id: String }
        var special: Ref? = nil
        var sequence: Ref? = nil
        enum CodingKeys: String, CodingKey { case special = "SpecialToken", sequence = "Sequence" }
    }
    struct File: Decodable {
        struct Model: Decodable { let type: String; let unk_id: Int; let byte_fallback: Bool; let vocab: [Entry] }
        struct Added: Decodable {
            let id: Int; let content: String
            let single_word: Bool; let lstrip: Bool; let rstrip: Bool; let normalized: Bool; let special: Bool
        }
        struct Template: Decodable {
            struct Special: Decodable { let ids: [Int] }
            let type: String; let pair: [Item]; let special_tokens: [String: Special]
        }
        let model: Model
        let post_processor: Template
        let added_tokens: [Added]
    }

    static let invalid = FactExtractionError.invalidRequest("cross-encoder judge tokenizer is invalid")
    static let marker: Unicode.Scalar = "\u{2581}"
    // The normalizer and the pre-tokenizer are compared as whole JSON objects (`sameJSON`), so an extra key or a
    // number where a bool belongs refuses the file too.
    // NSDictionary is not Sendable, so they are built per load rather than stored.
    private static var normalizer: NSDictionary {
        ["type": "Sequence", "normalizers": [
            ["type": "Replace", "pattern": ["Regex": #"\s{2,}|[\n\r\t]"#], "content": " "],
            ["type": "NFC"],
            ["type": "Strip", "strip_left": false, "strip_right": true]]]
    }
    /// The bare Metaspace, or a Sequence of that one step.
    private static var preTokenizers: [NSDictionary] {
        let metaspace: NSDictionary = ["type": "Metaspace", "replacement": "\u{2581}", "prepend_scheme": "always", "split": true]
        return [metaspace, ["type": "Sequence", "pretokenizers": [metaspace]]]
    }
    private static let pairTemplate = [Item(special: .init(id: "[CLS]")), Item(sequence: .init(id: "A")),
                                       Item(special: .init(id: "[SEP]")), Item(sequence: .init(id: "B")),
                                       Item(special: .init(id: "[SEP]"))]

    /// Trie edges: (node << 8 | byte) → child node.
    let edges: [UInt64: Int]
    /// The vocab id a trie node ends, or -1.
    let terminal: [Int32]
    let scores: [Double]
    let unknownScore: Double
    let unkID: Int32
    /// The added special tokens as scalars, longest first, so the first match
    /// at a position is the longest (HF's leftmost-longest split).
    let specials: [([Unicode.Scalar], Int32)]
    let cls: Int32
    let sep: Int32
    /// `[PAD]`'s id, which the model feed pads with.
    let padID: Int32

    /// Reads and checks the tokenizer at `url`: a Unigram model with no byte
    /// fallback, an `unk_id` inside the vocab, each entry a [piece, score]
    /// pair with a non-empty piece and a finite score, and at most Int32's
    /// ids; exactly the normalizer Replace / NFC / Strip(right) and the
    /// Metaspace(`▁`, always, split) pre-tokenizer above, no key added; a
    /// TemplateProcessing pair `[CLS] A [SEP] B [SEP]` (kinds and ids; the
    /// type ids are not read) whose two
    /// specials have one id each, inside 0...Int32.max; added tokens that are all special, not
    /// normalized, not stripped and not single-word, with distinct ids inside
    /// Int32, `[PAD]` among them.
    ///
    /// - Throws: `FactExtractionError.invalidRequest("cross-encoder judge tokenizer is invalid")`
    ///   for an unreadable file or any other shape.
    public init(url: URL) throws {
        guard let data = try? Data(contentsOf: url), let file = try? JSONDecoder().decode(File.self, from: data),
              let root = (try? JSONSerialization.jsonObject(with: data)) as? NSDictionary,
              Self.sameJSON(root["normalizer"], Self.normalizer),
              Self.preTokenizers.contains(where: { Self.sameJSON(root["pre_tokenizer"], $0) }) else {
            throw Self.invalid
        }
        let added = try Self.addedTokens(file.added_tokens)
        guard let pad = added["[PAD]"], file.post_processor.type == "TemplateProcessing", file.post_processor.pair == Self.pairTemplate,
              let cls = Self.singleID(file.post_processor.special_tokens["[CLS]"]),
              let sep = Self.singleID(file.post_processor.special_tokens["[SEP]"]) else {
            throw Self.invalid
        }
        let model = file.model, vocab = model.vocab
        guard model.type == "Unigram", !model.byte_fallback, vocab.indices.contains(model.unk_id),
              vocab.count <= Int(Int32.max) + 1, vocab.allSatisfy({ $0.score.isFinite && !$0.piece.isEmpty }) else {
            throw Self.invalid
        }
        var edges: [UInt64: Int] = [:]
        var terminal: [Int32] = [-1]
        for (id, entry) in vocab.enumerated() {
            var node = 0
            for byte in entry.piece.utf8 {
                let key = UInt64(node) << 8 | UInt64(byte)
                if let next = edges[key] {
                    node = next
                } else {
                    node = terminal.count
                    edges[key] = node
                    terminal.append(-1)
                }
            }
            terminal[node] = Int32(id)
        }
        self.edges = edges
        self.terminal = terminal
        scores = vocab.map(\.score)
        // tokenizers' Unigram scores an unknown piece at the minimum vocab score minus K_UNK_PENALTY (10).
        unknownScore = (scores.min() ?? 0) - 10
        unkID = Int32(model.unk_id)
        specials = added.map { (Array($0.key.unicodeScalars), $0.value) }.sorted { $0.0.count > $1.0.count }
        self.cls = cls
        self.sep = sep
        padID = pad
    }
}
