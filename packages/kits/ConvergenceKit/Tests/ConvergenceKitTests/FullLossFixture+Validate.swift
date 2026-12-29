@testable import ConvergenceKit

extension FullLossFixture {
    func validate(
        nowMilliseconds: UInt64 = 1_500,
        knownCompetingChildDigests: [SecretRecordDigest] = [],
        currentSnapshot: SecretControlSnapshot? = nil,
        recoveryVerifier: RecoveryAuthorityVerifier? = nil
    ) throws -> SecretControlSnapshot {
        try SecretPolicyValidator.validateFullLossRecoveryTransition(
            currentSnapshot: currentSnapshot ?? self.currentSnapshot,
            preparedTransition: prepared,
            knownCompetingChildDigests: knownCompetingChildDigests,
            externalFreshness: externalFreshness,
            appNamespace: Self.appNamespace,
            estateID: Self.estateID,
            nowMilliseconds: nowMilliseconds,
            digester: RecoveryAuthorityDigester(),
            signatureVerifier: ReplacementSignatureVerifier(),
            recoveryVerifier: recoveryVerifier
                ?? RecoveryAuthorityVerifier(
                    expectedAuthorizationKey: currentRecoveryKey,
                    expectedSigningKey: replacementSigningKey,
                    expectedAgreementKey: replacementAgreementKey,
                    acceptSigningPossession: true,
                    acceptAgreementPossession: true
                )
        )
    }
}
