// TransferJobStatePayload.swift
//
// A transfer job's state (`TransferJobState` in the Community contract), the
// `job` of `GET /api/lane/transfer/job`: states, progress, counts and filtered
// codes, never record text (MOOT_MGR_SPEC §17.2). The receipt is daemon text,
// so it is kept only in the shape the daemon writes for this job
// (`import-<jobID>-<count>` or `export-<jobID>-<count>`, mootx01
// CommunityTransferCoordinator.swift); a cancellation's stage is written as
// `stage` and its counts as `stageCounts`.

import Foundation

/// One job state with the fields its variant carries. Nil fields are not
/// written.
struct TransferJobStatePayload: Encodable, Equatable, Sendable {
    let state: String
    let processed: Int?
    let total: Int?
    let reason: String?
    let counts: TransferCountsPayload?
    let receipt: String?
    let partial: TransferCountsPayload?
    let stage: String?
    let stageCounts: TransferCountsPayload?

    /// Nil unless `state` is a JSON object whose `state` is a known variant
    /// with the fields it requires, each with its type, and progress at least
    /// zero. A receipt that is not `import-` or `export-`, then `jobId`, then
    /// `-` and digits, is dropped.
    init?(jobId: String, state: Data) {
        guard let wire = try? JSONDecoder().decode(Wire.self, from: state) else { return nil }
        self.state = wire.state
        processed = wire.processed
        total = wire.total
        reason = wire.reason
        counts = wire.counts
        receipt = wire.receipt.flatMap { Self.isReceipt($0, of: jobId) ? $0 : nil }
        partial = wire.partial
        stage = wire.stage?.stage
        stageCounts = wire.stage?.counts
    }

    /// Whether `receipt` is `import-<jobId>-<digits>` or `export-<jobId>-<digits>`.
    private static func isReceipt(_ receipt: String, of jobId: String) -> Bool {
        let prefixes = ["import-\(jobId)-", "export-\(jobId)-"]
        guard let prefix = prefixes.first(where: { receipt.hasPrefix($0) }) else { return false }
        let digits = receipt.utf8.dropFirst(prefix.utf8.count)
        return !digits.isEmpty && digits.allSatisfy { (0x30...0x39).contains($0) }
    }

    /// The fields of the daemon's job state, before the receipt is checked.
    private struct Wire: Decodable {
        let state: String
        var processed: Int?
        var total: Int?
        var reason: String?
        var counts: TransferCountsPayload?
        var receipt: String?
        var partial: TransferCountsPayload?
        var stage: TransferCancellationStageReply?

        private enum WireKeys: String, CodingKey {
            case state, processed, total, reason, counts, receipt, partial, stage
        }

        init(from decoder: any Decoder) throws {
            let container = try decoder.container(keyedBy: WireKeys.self)
            state = try container.decode(String.self, forKey: .state)
            switch state {
            case "queued":
                break
            case "running":
                processed = try container.decodeIfPresent(Int.self, forKey: .processed)
                total = try container.decodeIfPresent(Int.self, forKey: .total)
                guard (processed ?? 0) >= 0, (total ?? 0) >= 0 else {
                    throw DecodingError.dataCorruptedError(forKey: .processed, in: container,
                                                           debugDescription: "negative progress")
                }
            case "waiting":
                reason = TransferReasonCodes.filter(try container.decode(String.self, forKey: .reason))
            case "completed":
                counts = try container.decode(TransferCountsPayload.self, forKey: .counts)
                receipt = try container.decode(String.self, forKey: .receipt)
            case "failed":
                reason = TransferReasonCodes.filter(try container.decode(String.self, forKey: .reason))
                partial = try container.decodeIfPresent(TransferCountsPayload.self, forKey: .partial)
            case "cancelled":
                stage = try container.decode(TransferCancellationStageReply.self, forKey: .stage)
            default:
                throw DecodingError.dataCorruptedError(forKey: .state, in: container, debugDescription: "unknown state")
            }
        }
    }
}
