// TransferCancellationStageReply.swift
//
// A cancellation stage (`CancellationStage` in the Community contract) as a
// cancelled job or a cancel reply carries it: `{stage, counts?}`. The payloads
// that read it write the stage and its counts as two flat fields.

/// The stage a job was cancelled at and, past `beforeCommit`, what had
/// committed by then.
struct TransferCancellationStageReply: Decodable, Equatable, Sendable {
    let stage: String
    let counts: TransferCountsPayload?

    private enum WireKeys: String, CodingKey {
        case stage, counts
    }

    /// Fails unless `stage` is `beforeCommit`, or `duringCommit` or
    /// `afterCommit` with its counts.
    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: WireKeys.self)
        stage = try container.decode(String.self, forKey: .stage)
        switch stage {
        case "beforeCommit":
            counts = nil
        case "duringCommit", "afterCommit":
            counts = try container.decode(TransferCountsPayload.self, forKey: .counts)
        default:
            throw DecodingError.dataCorruptedError(forKey: .stage, in: container, debugDescription: "unknown stage")
        }
    }
}
