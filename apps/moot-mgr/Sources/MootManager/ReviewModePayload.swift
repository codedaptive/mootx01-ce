// ReviewModePayload.swift
//
// One review mode of the dashboard (`ReviewModeState` in the Community
// contract): a kind and its status, with the field that status carries. The
// daemon's `sessionID` is read; `sessionId` is written. A blocked reason passes
// through `ReviewReasonCodes.filter`.

/// One mode: `kind`, `status`, and the field its status carries. Fields the
/// status does not carry are nil and are not written.
struct ReviewModePayload: Codable, Equatable, Sendable {
    let kind: String
    let status: String
    let sessionId: String?
    let receipt: ReviewReceiptPayload?
    let reason: String?

    private enum WireKeys: String, CodingKey {
        case kind, status, sessionID, receipt, reason
    }

    /// Each status and the field it requires (and the only one read).
    private static let statuses: [String: WireKeys?] = [
        "available": nil, "due": nil, "inProgress": .sessionID, "completed": .receipt, "blocked": .reason,
    ]

    /// Fails unless `kind` is a review kind and `status` a known status with the
    /// field it requires, of its type.
    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: WireKeys.self)
        kind = try container.decode(String.self, forKey: .kind)
        status = try container.decode(String.self, forKey: .status)
        guard ReviewKindArguments.kinds.contains(kind), let field = Self.statuses[status] else {
            throw DecodingError.dataCorruptedError(forKey: .status, in: container, debugDescription: "unknown mode")
        }
        sessionId = field == .sessionID ? try container.decode(String.self, forKey: .sessionID) : nil
        receipt = field == .receipt ? try container.decode(ReviewReceiptPayload.self, forKey: .receipt) : nil
        reason = field == .reason ? ReviewReasonCodes.filter(try container.decode(String.self, forKey: .reason)) : nil
    }
}
