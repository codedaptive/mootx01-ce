import Foundation

/// Signed acknowledgement that full-loss recovery cannot prove old-device erasure.
public struct FullLossRecoveryWarningAcknowledgement:
    Sendable,
    Codable,
    Hashable
{
    public let semanticIdentifier: String
    public let version: UInt16
    public let acknowledgement: String

    public init(
        semanticIdentifier: String = FullLossRecoveryContract
            .warningSemanticIdentifier,
        version: UInt16 = FullLossRecoveryContract.warningVersion,
        acknowledgement: String
    ) throws {
        guard
            semanticIdentifier
                == FullLossRecoveryContract.warningSemanticIdentifier,
            version == FullLossRecoveryContract.warningVersion,
            acknowledgement == "acknowledged-no-erasure-and-rollback-risk"
        else {
            throw FullLossRecoveryContractError.invalidWarningAcknowledgement
        }
        self.semanticIdentifier = semanticIdentifier
        self.version = version
        self.acknowledgement = acknowledgement
    }

    func canonicalValue() throws -> Data {
        try SecretSyncCanonicalValue.sequence([
            SecretSyncCanonicalValue.string(semanticIdentifier),
            SecretSyncCanonicalValue.uint16(version),
            SecretSyncCanonicalValue.string(acknowledgement),
        ])
    }

    private enum CodingKeys: String, CodingKey {
        case semanticIdentifier, version, acknowledgement
    }

    public init(from decoder: Decoder) throws {
        let values = try decoder.container(keyedBy: CodingKeys.self)
        try self.init(
            semanticIdentifier: values.decode(
                String.self,
                forKey: .semanticIdentifier
            ),
            version: values.decode(UInt16.self, forKey: .version),
            acknowledgement: values.decode(
                String.self,
                forKey: .acknowledgement
            )
        )
    }
}
