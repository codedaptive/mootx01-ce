import Foundation

/// One short-lived, replay-bounded challenge for a full-loss operation.
public struct FullLossRecoveryChallenge: Sendable, Codable, Hashable {
    public let requestID: UUID
    public let challengeID: UUID
    public let sessionID: UUID
    public let nonce: Data
    public let issuedAtMilliseconds: UInt64
    public let expiresAtMilliseconds: UInt64

    public init(
        requestID: UUID,
        challengeID: UUID,
        sessionID: UUID,
        nonce: Data,
        issuedAtMilliseconds: UInt64,
        expiresAtMilliseconds: UInt64
    ) throws {
        guard nonce.count >= FullLossRecoveryContract.minimumNonceByteCount else {
            throw FullLossRecoveryContractError.invalidNonce
        }
        guard
            expiresAtMilliseconds > issuedAtMilliseconds,
            expiresAtMilliseconds - issuedAtMilliseconds
                <= FullLossRecoveryContract.maximumTTLMilliseconds
        else {
            throw FullLossRecoveryContractError.invalidTimeWindow
        }
        self.requestID = requestID
        self.challengeID = challengeID
        self.sessionID = sessionID
        self.nonce = nonce
        self.issuedAtMilliseconds = issuedAtMilliseconds
        self.expiresAtMilliseconds = expiresAtMilliseconds
    }

    /// Applies the exact half-open law `issuedAt <= now < expiresAt`.
    public func isValid(atMilliseconds now: UInt64) -> Bool {
        issuedAtMilliseconds <= now && now < expiresAtMilliseconds
    }

    private enum CodingKeys: String, CodingKey {
        case requestID, challengeID, sessionID, nonce
        case issuedAtMilliseconds, expiresAtMilliseconds
    }

    public init(from decoder: Decoder) throws {
        let values = try decoder.container(keyedBy: CodingKeys.self)
        try self.init(
            requestID: values.decode(UUID.self, forKey: .requestID),
            challengeID: values.decode(UUID.self, forKey: .challengeID),
            sessionID: values.decode(UUID.self, forKey: .sessionID),
            nonce: values.decode(Data.self, forKey: .nonce),
            issuedAtMilliseconds: values.decode(
                UInt64.self,
                forKey: .issuedAtMilliseconds
            ),
            expiresAtMilliseconds: values.decode(
                UInt64.self,
                forKey: .expiresAtMilliseconds
            )
        )
    }
}
