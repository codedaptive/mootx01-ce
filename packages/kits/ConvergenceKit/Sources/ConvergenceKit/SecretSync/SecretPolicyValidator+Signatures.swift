import Foundation

extension SecretPolicyValidator {
    static func validateSignatures(
        records: SecretControlRecords,
        commit: SecretTransitionCommit,
        credentialsByID: [DeviceCredentialID: TrustedDeviceCredential],
        authorityTrustRecordsByID: [DeviceCredentialID: DeviceTrustRecord],
        signatureVerifier: any SecretSignatureVerifying
    ) throws {
        let policy = records.signedPolicy
        let policySigner = try activeCredential(
            policy.policy.signerCredentialID,
            at: commit.policyEpoch,
            credentialsByID: credentialsByID,
            trustRecordsByID: authorityTrustRecordsByID
        )
        guard try signatureVerifier.verify(
            signature: policy.signature,
            canonicalBytes: policy.policy.canonicalBytes(),
            signingPublicKey: policySigner.signingPublicKey
        ) else {
            throw SecretPolicyValidationError.signatureRejected
        }

        for receipt in records.purgeReceipts {
            let receiptSigner = try activeCredential(
                receipt.signerCredentialID,
                at: commit.policyEpoch,
                credentialsByID: credentialsByID,
                trustRecordsByID: authorityTrustRecordsByID
            )
            guard try signatureVerifier.verify(
                signature: receipt.signature,
                canonicalBytes: receipt.signingBytes(),
                signingPublicKey: receiptSigner.signingPublicKey
            ) else {
                throw SecretPolicyValidationError.signatureRejected
            }
        }

        let commitSigner = try activeCredential(
            commit.signerCredentialID,
            at: commit.policyEpoch,
            credentialsByID: credentialsByID,
            trustRecordsByID: authorityTrustRecordsByID
        )
        guard try signatureVerifier.verify(
            signature: commit.signature,
            canonicalBytes: commit.signingBytes(),
            signingPublicKey: commitSigner.signingPublicKey
        ) else {
            throw SecretPolicyValidationError.signatureRejected
        }
    }

    private static func activeCredential(
        _ id: DeviceCredentialID,
        at policyEpoch: UInt64,
        credentialsByID: [DeviceCredentialID: TrustedDeviceCredential],
        trustRecordsByID: [DeviceCredentialID: DeviceTrustRecord]
    ) throws -> TrustedDeviceCredential {
        guard
            let credential = credentialsByID[id],
            credential.status == .active
        else {
            throw SecretPolicyValidationError.signerNotTrusted
        }
        guard let trustRecord = trustRecordsByID[id] else {
            throw SecretPolicyValidationError.signerNotTrusted
        }
        guard trustRecord.deviceID == credential.deviceID else {
            throw SecretPolicyValidationError.trustedDeviceMismatch
        }
        guard trustRecord.trustState == .trusted else {
            throw SecretPolicyValidationError.signerNotTrusted
        }
        guard trustRecord.effectivePolicyEpoch <= policyEpoch else {
            throw SecretPolicyValidationError.trustRecordNotEffective
        }
        return credential
    }
}
