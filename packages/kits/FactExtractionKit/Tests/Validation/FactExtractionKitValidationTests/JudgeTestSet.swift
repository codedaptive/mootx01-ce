import CryptoKit
import Foundation

/// The lab's English judge test set (M-judge-1): one JSON row per line with
/// `row_id`, `text`, `claim` and `kind`. The file is pinned by its sha256,
/// checked before parsing: a different file is not measured.
struct JudgeTestSet {
    struct Row: Decodable {
        let rowID: String, text: String, claim: String, kind: String
        enum CodingKeys: String, CodingKey { case rowID = "row_id", text, claim, kind }
    }

    static let sha256 = "7151bca16f24b8c46794edb02b6b77021f6b1edbd46436585b9b069f253e26ba"

    let rows: [Row]

    init(url: URL) throws {
        let bytes = try Data(contentsOf: url)
        let digest = SHA256.hash(data: bytes).map { String(format: "%02x", $0) }.joined()
        guard digest == Self.sha256 else {
            throw JudgeValidationFailure("test set sha256 is \(digest), expected \(Self.sha256)")
        }
        rows = try bytes.split(separator: UInt8(ascii: "\n")).map { try JSONDecoder().decode(Row.self, from: Data($0)) }
    }
}
