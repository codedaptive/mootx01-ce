// TransferCountsPayload.swift
//
// A transfer's record counts (`TransferCounts` in the Community contract), as a
// completed, failed or cancelled job carries them. Counts only, no record text.

/// How many records were transferred, skipped, conflicted, excluded and
/// failed; each at least zero.
struct TransferCountsPayload: Codable, Equatable, Sendable {
    let transferred: Int
    let skipped: Int
    let conflicted: Int
    let excluded: Int
    let failed: Int

    private enum CodingKeys: String, CodingKey {
        case transferred, skipped, conflicted, excluded, failed
    }

    /// Fails unless all five counts are integers at least zero.
    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        transferred = try container.decode(Int.self, forKey: .transferred)
        skipped = try container.decode(Int.self, forKey: .skipped)
        conflicted = try container.decode(Int.self, forKey: .conflicted)
        excluded = try container.decode(Int.self, forKey: .excluded)
        failed = try container.decode(Int.self, forKey: .failed)
        guard [transferred, skipped, conflicted, excluded, failed].allSatisfy({ $0 >= 0 }) else {
            throw DecodingError.dataCorruptedError(forKey: .transferred, in: container, debugDescription: "negative count")
        }
    }
}
