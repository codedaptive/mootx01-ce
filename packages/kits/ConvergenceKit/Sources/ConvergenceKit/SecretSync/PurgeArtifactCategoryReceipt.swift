import Foundation

/// Structurally bound category-specific view of a signed purge receipt.
///
/// Construction proves exact record-field bindings only. A later validator
/// must still verify the receipt signature against the responding credential.
public struct PurgeArtifactCategoryReceipt: Sendable, Hashable {
    public let key: PurgeArtifactReceiptKey
    public let signedReceipt: SignedPurgeReceipt

    public init(
        requirement: PurgeRequirement,
        category: PurgeArtifactCategory,
        signedReceipt: SignedPurgeReceipt
    ) throws {
        guard
            signedReceipt.requirementDigest == requirement.recordDigest,
            signedReceipt.scopeID == requirement.scopeID,
            signedReceipt.policyEpoch == requirement.policyEpoch,
            signedReceipt.policyDigest == requirement.policyDigest,
            signedReceipt.supersededGenerationID
                == requirement.supersededGenerationID,
            signedReceipt.replacementGenerationID
                == requirement.replacementGenerationID,
            signedReceipt.respondingCredentialID
                == requirement.targetCredentialID,
            signedReceipt.signerCredentialID
                == requirement.targetCredentialID,
            requirement.requiredCategories.contains(category),
            signedReceipt.coveredCategories == requirement.requiredCategories,
            signedReceipt.status == .completed
        else {
            throw SecretSyncInterfaceError.invalidPurgeReceipt
        }
        self.key = PurgeArtifactReceiptKey(
            requirementDigest: requirement.recordDigest,
            category: category,
            respondingCredentialID: requirement.targetCredentialID
        )
        self.signedReceipt = signedReceipt
    }
}
