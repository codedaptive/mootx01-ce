import Foundation

extension SecretPolicyValidator {
    static func validatePurge(
        records: SecretControlRecords,
        commit: SecretTransitionCommit,
        currentSnapshot: SecretControlSnapshot?
    ) throws {
        let requirementDigests = records.purgeRequirements.map(\.recordDigest)
        guard requirementDigests == commit.purgeRequirementDigests else {
            throw SecretPolicyValidationError.referenceMismatch(
                field: "purgeRequirementDigests"
            )
        }
        guard records.purgeRequirements.count == records.purgeReceipts.count else {
            throw SecretPolicyValidationError.incompletePurgeReceipts
        }
        let receiptDigests = records.purgeReceipts.map(\.recordDigest)
        guard receiptDigests == commit.purgeReceiptDigests else {
            throw SecretPolicyValidationError.referenceMismatch(
                field: "purgeReceiptDigests"
            )
        }

        var receiptsByRequirement: [
            SecretRecordDigest: SignedPurgeReceipt
        ] = [:]
        if let currentSnapshot {
            let priorRecipients = Set(
                currentSnapshot.records.signedPolicy.policy
                    .authorizedRecipientCredentialIDs
            )
            let candidateRecipients = Set(
                records.signedPolicy.policy.authorizedRecipientCredentialIDs
            )
            let removedRecipients = priorRecipients.subtracting(candidateRecipients)
            let requiredTargets = Set(
                records.purgeRequirements.map(\.targetCredentialID)
            )
            guard
                requiredTargets == removedRecipients,
                records.purgeRequirements.count == removedRecipients.count
            else {
                throw SecretPolicyValidationError.purgeCoverageMismatch
            }
        }
        for receipt in records.purgeReceipts {
            guard receiptsByRequirement[receipt.requirementDigest] == nil else {
                throw SecretPolicyValidationError.purgeCoverageMismatch
            }
            receiptsByRequirement[receipt.requirementDigest] = receipt
        }
        for requirement in records.purgeRequirements {
            guard
                requirement.scopeID == commit.scopeID,
                requirement.policyEpoch == commit.policyEpoch,
                requirement.policyDigest == commit.policyDigest,
                requirement.replacementGenerationID == commit.generationID,
                requirement.supersededGenerationID
                    == currentSnapshot?.commit.generationID
            else {
                throw SecretPolicyValidationError.purgeCoverageMismatch
            }
            guard let receipt = receiptsByRequirement[requirement.recordDigest] else {
                throw SecretPolicyValidationError.incompletePurgeReceipts
            }
            guard
                receipt.status == .completed,
                receipt.coveredCategories == requirement.requiredCategories,
                receipt.scopeID == requirement.scopeID,
                receipt.policyEpoch == requirement.policyEpoch,
                receipt.policyDigest == requirement.policyDigest,
                receipt.supersededGenerationID
                    == requirement.supersededGenerationID,
                receipt.replacementGenerationID
                    == requirement.replacementGenerationID,
                receipt.respondingCredentialID == requirement.targetCredentialID,
                receipt.signerCredentialID == receipt.respondingCredentialID
            else {
                throw SecretPolicyValidationError.purgeCoverageMismatch
            }
        }
    }
}
