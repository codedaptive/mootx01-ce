import FactExtractionKit
import Foundation

/// The `CrossEncoderPromptFormat` texts a cross-encoder judge scores, rendered
/// exactly as the lab does (`checker_text.split_sentences`,
/// `checker_text.pack_chunks` and `export_bonsai_judges.ce_case`): the claim is
/// the hypothesis, and the span text, cut into sentences (the one step the
/// formats differ in) and packed into chunks of up to 400 tokens (a longer
/// sentence is its own chunk), is the premise of one pair per chunk. Pure
/// string work over a token count. Rust twin:
/// `fact_extraction_kit_providers::cross_encoder_judge_text`; both are pinned
/// by `Tests/Conformance/cross_encoder_judge_v1.json` (v1) and the
/// `cross_encoder_judge_j_v23_*` vectors and `cross_encoder_tokenizer_edges_v2.json` (v2).
public enum CrossEncoderJudgeText {
    /// `cross-encoder-judge-v1`'s `prompt_format` on Core AI.
    public static let promptFormat = CrossEncoderPromptFormat.chunkmaxV1.rawValue
    /// The most tokens (without specials) a chunk packs before it closes,
    /// fixed by the format id (the lab's nli checker chunk).
    public static let chunkTokens = 400
    /// The specials the pair template adds: `[CLS] A [SEP] B [SEP]`.
    static let pairSpecials = 3

    public static func claim(_ candidate: FactJudgeCandidate) -> String {
        let fields = BonsaiJudgeText.sortedNames(candidate.fields)
            .map { ensureASCIIString($0) + ": " + ensureASCIIString(candidate.fields[$0, default: ""]) }
        return "{\"fields\": {" + fields.joined(separator: ", ") + "}, \"template\": " + ensureASCIIString(candidate.template) + "}"
    }

    /// A JSON string as Python's `json.dumps` writes it with
    /// `ensure_ascii=True`: `"` and `\` escaped, `\b \f \n \r \t` by name, every
    /// other UTF-16 unit outside U+0020...U+007E as `\uxxxx` (lowercase hex),
    /// so a scalar above U+FFFF is written as its surrogate pair.
    static func ensureASCIIString(_ text: String) -> String {
        var out = "\""
        for unit in text.utf16 {
            switch unit {
            case 0x22: out += "\\\""
            case 0x5C: out += "\\\\"
            case 0x08: out += "\\b"
            case 0x0C: out += "\\f"
            case 0x0A: out += "\\n"
            case 0x0D: out += "\\r"
            case 0x09: out += "\\t"
            case 0x20...0x7E: out.unicodeScalars.append(Unicode.Scalar(UInt8(unit)))
            default: out += String(format: "\\u%04x", unit)
            }
        }
        return out + "\""
    }

    /// The refusal for a claim whose ids and the pair's specials come to
    /// `tokens` when the package takes at most `maxTokens`, or nil when at
    /// least one premise token fits. A refused claim fails the source as
    /// `inferenceFailed` before any chunking or model work.
    public static func lengthRefusal(tokens: Int, maxTokens: Int) -> String? {
        tokens >= maxTokens
            ? "cross-encoder judge: claim is \(tokens) tokens with the pair's specials, leaving no premise token in the package's max_tokens \(maxTokens)"
            : nil
    }

    /// `cross-encoder-nli-chunkmax-v1`'s sentences:
    /// `splitSentences(_:format:)` with `.chunkmaxV1`.
    public static func splitSentences(_ text: String) -> [String] {
        splitSentences(text, format: .chunkmaxV1)
    }

    /// `re.split(r'(?<=[.!?])\s+', line)` with Python's `\s` (`str.isspace`).
    static func lineSentences(_ line: [Unicode.Scalar]) -> [String] {
        var pieces: [String] = [], start = 0, index = 0
        while index < line.count {
            guard index > 0, ".!?".unicodeScalars.contains(line[index - 1]), BonsaiJudgeText.isPythonSpace(line[index]) else {
                index += 1
                continue
            }
            pieces.append(String(String.UnicodeScalarView(line[start..<index])))
            while index < line.count, BonsaiJudgeText.isPythonSpace(line[index]) { index += 1 }
            start = index
        }
        pieces.append(String(String.UnicodeScalarView(line[start...])))
        return pieces
    }

    /// `checker_text.pack_chunks`: whole sentences packed greedily, a chunk
    /// closing when the next sentence would take it past `size` counted
    /// tokens, joined with " "; a sentence over `size` is a chunk of its own,
    /// and no sentences give one empty chunk.
    public static func packChunks(_ sentences: [String], size: Int, count: (String) -> Int) -> [String] {
        var chunks: [String] = [], current: [String] = [], total = 0
        for sentence in sentences.isEmpty ? [""] : sentences {
            let tokens = count(sentence)
            if !current.isEmpty, total + tokens > size {
                chunks.append(current.joined(separator: " "))
                current = []
                total = 0
            }
            current.append(sentence)
            total += tokens
        }
        chunks.append(current.joined(separator: " "))
        return chunks
    }
}
