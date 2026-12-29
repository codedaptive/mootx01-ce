import Foundation

extension RecoveryRecipientDescriptor {
    init(recoveryCanonicalValue bytes: Data) throws {
        let values = try RecoveryCanonicalFields.sequence(bytes)
        guard values.count == 7 else {
            throw FullLossRecoveryContractError.invalidCanonicalShape
        }
        try self.init(
            recoveryRecipientID: RecoveryCanonicalFields.uuid(values[0]),
            keyAgreementPublicKey: KeyAgreementPublicKeyDescriptor(
                algorithmIdentifier: RecoveryCanonicalFields.string(values[1]),
                keyIdentifier: values[2],
                publicKeyBytes: values[3]
            ),
            authorizationSigningPublicKey: SigningPublicKeyDescriptor(
                algorithmIdentifier: RecoveryCanonicalFields.string(values[4]),
                keyIdentifier: values[5],
                publicKeyBytes: values[6]
            )
        )
    }
}
