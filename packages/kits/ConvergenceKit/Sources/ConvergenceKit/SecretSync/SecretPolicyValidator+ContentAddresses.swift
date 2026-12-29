import Foundation

extension SecretPolicyValidator {
    static func validateContentAddresses(
        records: SecretControlRecords,
        commit: SecretTransitionCommit,
        digester: any SecretSyncDigesting
    ) throws {
        try requireDigest(
            records.signedPolicy.policy.scopeSnapshot,
            expected: records.signedPolicy.policy.scopeSnapshot.snapshotDigest,
            domain: .secretScopeSnapshot,
            digester: digester
        )
        try requireDigest(
            records.signedPolicy,
            expected: records.signedPolicy.recordDigest,
            domain: .signedSecretPolicyEpoch,
            digester: digester
        )
        try requireDigest(
            records.sealedPayload,
            expected: records.sealedPayload.recordDigest,
            domain: .sealedPayload,
            digester: digester
        )
        for envelope in records.recipientEnvelopes {
            try requireDigest(
                envelope,
                expected: envelope.recordDigest,
                domain: .recipientKeyEnvelope,
                digester: digester
            )
        }
        if let recoveryEnvelope = records.recoveryEnvelope {
            try requireDigest(
                recoveryEnvelope,
                expected: recoveryEnvelope.recordDigest,
                domain: .recoveryEnvelope,
                digester: digester
            )
        }
        for requirement in records.purgeRequirements {
            try requireDigest(
                requirement,
                expected: requirement.recordDigest,
                domain: .purgeRequirement,
                digester: digester
            )
        }
        for receipt in records.purgeReceipts {
            try requireDigest(
                receipt,
                expected: receipt.recordDigest,
                domain: .purgeReceipt,
                digester: digester
            )
        }
        if let authorization = records.recoveryAuthorization {
            try requireDigest(
                authorization,
                expected: authorization.recordDigest,
                domain: .fullLossRecoveryAuthorization,
                digester: digester
            )
        }
        try requireDigest(
            commit,
            expected: commit.recordDigest,
            domain: .secretTransitionCommit,
            digester: digester
        )
    }
}
