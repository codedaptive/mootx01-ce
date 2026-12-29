import Foundation
import CryptoKit

/// The upstream LLMLingua word-weighted percentile uses cl100k_base counts,
/// including tokenizer word markers. This counter is independent of model tokens.
public final class LLMLinguaBudgetTokenizer: @unchecked Sendable {
    public enum Failure: Error { case invalidRanks(String), specialToken(String), incompleteCoverage }
    private let ranks: [Data: Int]
    private let pattern: NSRegularExpression
    // SHA-256 of the one accepted ranks file, cl100k_base.tiktoken. init rejects any other file, so every count
    // is one of that file's counts.
    private static let digest = "223921b76ee99bde995b7ff738513eef100fb51d18c93597a113bcffe865b2a7"
    private static let specials = ["<|endoftext|>", "<|fim_prefix|>", "<|fim_middle|>", "<|fim_suffix|>", "<|endofprompt|>"]
    // Exact cl100k_base pattern from tiktoken_ext/openai_public.py.
    private static let expression = #"'(?i:[sdmt]|ll|ve|re)|[^\r\n\p{L}\p{N}]?+\p{L}++|\p{N}{1,3}+| ?[^\s\p{L}\p{N}]++[\r\n]*+|\s++$|\s*[\r\n]|\s+(?!\S)|\s"#

    /// Loads the pinned `cl100k_base.tiktoken` rank file at `ranksURL`. Its SHA-256 must match the
    /// pinned digest. Each non-empty line must be two space-separated columns, a base64 byte string
    /// and an integer rank, and no byte string may repeat. The file must hold exactly 100,256 ranks,
    /// including every single byte. A failed check, or content that is not UTF-8, throws
    /// `Failure.invalidRanks`. File read errors and a failed compile of the split pattern are thrown
    /// as they occur.
    public init(ranksURL: URL) throws {
        let data = try Data(contentsOf: ranksURL)
        let hash = SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
        guard hash == Self.digest, let contents = String(data: data, encoding: .utf8) else {
            throw Failure.invalidRanks("Expected canonical cl100k_base.tiktoken SHA256 \(Self.digest)")
        }
        var loaded = [Data: Int](minimumCapacity: 100_256)
        for line in contents.split(separator: "\n") {
            let columns = line.split(separator: " ")
            guard columns.count == 2, let bytes = Data(base64Encoded: String(columns[0])),
                  let rank = Int(columns[1]), loaded.updateValue(rank, forKey: bytes) == nil else {
                throw Failure.invalidRanks("Malformed or duplicate BPE rank")
            }
        }
        // Cardinality of the pinned file: exactly 100,256 distinct mergeable ranks, including every single byte.
        // This is the cl100k_base rank count, not a model vocabulary or alias limit. The five special spellings
        // are checked separately, in count().
        guard loaded.count == 100_256, (0...255).allSatisfy({ loaded[Data([UInt8($0)])] != nil }) else {
            throw Failure.invalidRanks("Incomplete cl100k byte vocabulary")
        }
        ranks = loaded
        pattern = try NSRegularExpression(pattern: Self.expression)
    }

    /// Mirrors tiktoken.encode's default rejection of reserved token spellings.
    public func count(_ text: String) throws -> Int {
        for token in Self.specials where text.contains(token) { throw Failure.specialToken(token) }
        let source = text as NSString
        let matches = pattern.matches(in: text, range: NSRange(location: 0, length: source.length))
        var cursor = 0, count = 0
        for match in matches {
            guard match.range.location == cursor else { throw Failure.incompleteCoverage }
            cursor = NSMaxRange(match.range)
            count += pieceCount(Array(source.substring(with: match.range).utf8))
        }
        guard cursor == source.length else { throw Failure.incompleteCoverage }
        return count
    }

    private func pieceCount(_ bytes: [UInt8]) -> Int {
        if ranks[Data(bytes)] != nil { return 1 }
        var boundaries = Array(0...bytes.count)
        // Lowest rank wins; the first (leftmost) occurrence wins tied ranks.
        while boundaries.count > 2 {
            var bestRank = Int.max, bestIndex: Int?
            for index in 0..<(boundaries.count - 2) {
                if let rank = ranks[Data(bytes[boundaries[index]..<boundaries[index + 2]])], rank < bestRank {
                    bestRank = rank; bestIndex = index
                }
            }
            guard let bestIndex else { break }
            boundaries.remove(at: bestIndex + 1)
        }
        return boundaries.count - 1
    }
}
