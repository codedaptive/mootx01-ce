import Foundation

/// Immutable, content-addressed proof signed by current recovery authority.
public struct FullLossRecoveryAuthorization:
    Sendable,
    Codable,
    Hashable,
    SecretSyncCanonicalEncodable
{
    public let recordDigest: SecretRecordDigest
    public let intent: GlobalRecoveryTransitionIntent
    public let signature: Data

    public init(
        recordDigest: SecretRecordDigest,
        intent: GlobalRecoveryTransitionIntent,
        signature: Data
    ) throws {
        guard !signature.isEmpty else {
            throw FullLossRecoveryContractError.invalidAuthorization
        }
        self.recordDigest = recordDigest
        self.intent = intent
        self.signature = signature
    }

    public var canonicalDomain: SecretSyncCanonicalDomain {
        .fullLossRecoveryAuthorization
    }

    public func canonicalFields() throws -> [SecretSyncCanonicalField] {
        [
            .init(tag: 1, value: try intent.canonicalBytes()),
            .init(tag: 2, value: signature),
        ]
    }

    /// Returns the exact bytes signed by the current recovery authorization key.
    public func signingBytes() throws -> Data {
        try intent.canonicalBytes()
    }

    /// Strictly reconstructs an immutable proof from canonical transport bytes.
    public init(recordDigest: SecretRecordDigest, canonicalBytes: Data) throws {
        let fields = try RecoveryCanonicalFields(
            canonicalBytes,
            domain: .fullLossRecoveryAuthorization,
            required: [1, 2]
        )
        try self.init(
            recordDigest: recordDigest,
            intent: GlobalRecoveryTransitionIntent(
                canonicalBytes: fields.data(1)
            ),
            signature: fields.data(2)
        )
        guard try self.canonicalBytes() == canonicalBytes else {
            throw FullLossRecoveryContractError.invalidCanonicalShape
        }
    }

    private enum CodingKeys: String, CodingKey {
        case recordDigest, intent, signature
    }

    public init(from decoder: Decoder) throws {
        let values = try decoder.container(keyedBy: CodingKeys.self)
        try self.init(
            recordDigest: values.decode(
                SecretRecordDigest.self,
                forKey: .recordDigest
            ),
            intent: values.decode(
                GlobalRecoveryTransitionIntent.self,
                forKey: .intent
            ),
            signature: values.decode(Data.self, forKey: .signature)
        )
    }
}
