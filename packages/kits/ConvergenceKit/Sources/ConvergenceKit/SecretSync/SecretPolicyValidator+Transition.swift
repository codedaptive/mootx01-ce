import Foundation

extension SecretPolicyValidator {
    public static func validateTransition(
        currentSnapshot: SecretControlSnapshot?,
        stagedRecords: SecretControlRecords,
        commit: SecretTransitionCommit,
        trustedCredentials: [TrustedDeviceCredential],
        trustedDeviceRecords: [DeviceTrustRecord],
        knownCompetingChildDigests: [SecretRecordDigest],
        externalFreshness: SecretBootstrapFreshnessCommitment,
        digester: any SecretSyncDigesting,
        signatureVerifier: any SecretSignatureVerifying
    ) throws -> SecretControlSnapshot {
        guard
            stagedRecords.recoveryAuthorization == nil,
            commit.recoveryAuthorizationDigest == nil
        else {
            throw SecretPolicyValidationError.recoveryAuthorizationUnexpected
        }
        try validateMonotonicTransition(
            currentHead: currentSnapshot?.commit,
            candidate: commit,
            knownCompetingChildDigests: knownCompetingChildDigests
        )
        try validateBootstrapFreshness(
            localCommit: commit,
            against: externalFreshness
        )
        guard stagedRecords.state == .staged else {
            throw SecretPolicyValidationError.stagedStateRequired
        }

        var credentialsByID: [
            DeviceCredentialID: TrustedDeviceCredential
        ] = [:]
        for credential in trustedCredentials {
            guard credentialsByID[credential.credentialID] == nil else {
                throw SecretPolicyValidationError.duplicateTrustedCredential
            }
            credentialsByID[credential.credentialID] = credential
        }
        try validateContentAddresses(
            records: stagedRecords,
            commit: commit,
            digester: digester
        )
        let trustRecordsByID = try validateTrustBindings(
            trustedDeviceRecords,
            expectedDigests: stagedRecords.signedPolicy.policy
                .trustedDeviceRecordDigests,
            at: commit.policyEpoch,
            credentialsByID: credentialsByID,
            digester: digester
        )
        let authorityTrustRecordsByID: [
            DeviceCredentialID: DeviceTrustRecord
        ]
        if let currentSnapshot {
            authorityTrustRecordsByID = try validateTrustBindings(
                currentSnapshot.trustedDeviceRecords,
                expectedDigests: currentSnapshot.records.signedPolicy.policy
                    .trustedDeviceRecordDigests,
                at: currentSnapshot.commit.policyEpoch,
                credentialsByID: credentialsByID,
                digester: digester
            )
            try validateTrustMonotonicity(
                current: authorityTrustRecordsByID,
                candidate: trustRecordsByID
            )
        } else {
            authorityTrustRecordsByID = trustRecordsByID
        }
        try validateSignatures(
            records: stagedRecords,
            commit: commit,
            credentialsByID: credentialsByID,
            authorityTrustRecordsByID: authorityTrustRecordsByID,
            signatureVerifier: signatureVerifier
        )
        try validateReferences(
            records: stagedRecords,
            commit: commit,
            currentSnapshot: currentSnapshot,
            credentialsByID: credentialsByID,
            trustRecordsByID: trustRecordsByID
        )

        return try SecretControlSnapshot(
            commit: commit,
            records: stagedRecords.committedCopy(),
            trustedDeviceRecords: trustedDeviceRecords
        )
    }
}
