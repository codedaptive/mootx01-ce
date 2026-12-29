// Shared test setup for SecretSyncProtocolContractTests: purge, policy-entry and authoritative-snapshot fixtures.
import Foundation
import Testing
@testable import ConvergenceKit

// Support file past 150 lines: fixtureUUID must stay private (other SecretSync test
// files declare different ones), so the policy-entry and purge fixtures that call it
// are kept together here.

func expectMismatchedPurgeBindingsRejected(
    _ requirement: PurgeRequirement
) throws {
    try expectInvalidPurgeReceipt {
        _ = try PurgeArtifactCategoryReceipt(
            requirement: requirement,
            category: .plaintext,
            signedReceipt: purgeReceipt(
                for: requirement,
                signerCredentialID: fixtureCredentialID(999)
            )
        )
    }
    let otherGeneration = try PurgeRequirement(
        recordDigest: requirement.recordDigest,
        scopeID: requirement.scopeID,
        policyEpoch: requirement.policyEpoch,
        policyDigest: requirement.policyDigest,
        supersededGenerationID: requirement.supersededGenerationID,
        replacementGenerationID: SecretGenerationID(fixtureUUID(999)),
        targetCredentialID: requirement.targetCredentialID,
        requiredCategories: requirement.requiredCategories
    )
    try expectInvalidPurgeReceipt {
        _ = try PurgeArtifactCategoryReceipt(
            requirement: otherGeneration,
            category: .plaintext,
            signedReceipt: purgeReceipt(for: requirement)
        )
    }
    try expectInvalidPurgeReceipt {
        _ = try PurgeArtifactCategoryReceipt(
            requirement: requirement,
            category: .embedding,
            signedReceipt: purgeReceipt(for: requirement)
        )
    }
    try expectInvalidPurgeReceipt {
        _ = try PurgeArtifactCategoryReceipt(
            requirement: requirement,
            category: .plaintext,
            signedReceipt: purgeReceipt(
                for: requirement,
                coveredCategories: [.plaintext]
            )
        )
    }
}

private func expectInvalidPurgeReceipt(
    _ operation: () throws -> Void
) throws {
    do {
        try operation()
        Issue.record("purge receipt accepted mismatched requirement bindings")
    } catch let error as SecretSyncInterfaceError {
        #expect(error == .invalidPurgeReceipt)
    }
}

func purgeRequirement() throws -> PurgeRequirement {
    try PurgeRequirement(
        recordDigest: digest(0x71),
        scopeID: SecretScopeID(fixtureUUID(71)),
        policyEpoch: 2,
        policyDigest: digest(0x72),
        supersededGenerationID: SecretGenerationID(fixtureUUID(72)),
        replacementGenerationID: SecretGenerationID(fixtureUUID(73)),
        targetCredentialID: fixtureCredentialID(71),
        requiredCategories: [.plaintext, .searchIndex]
    )
}

func purgeReceipt(
    for requirement: PurgeRequirement,
    signerCredentialID: DeviceCredentialID? = nil,
    coveredCategories: [PurgeArtifactCategory]? = nil
) throws -> SignedPurgeReceipt {
    try SignedPurgeReceipt(
        recordDigest: digest(0x73),
        requirementDigest: requirement.recordDigest,
        scopeID: requirement.scopeID,
        policyEpoch: requirement.policyEpoch,
        policyDigest: requirement.policyDigest,
        supersededGenerationID: requirement.supersededGenerationID,
        replacementGenerationID: requirement.replacementGenerationID,
        respondingCredentialID: requirement.targetCredentialID,
        coveredCategories: coveredCategories ?? requirement.requiredCategories,
        status: .completed,
        signerCredentialID: signerCredentialID
            ?? requirement.targetCredentialID,
        signature: Data([0x74])
    )
}

func policyStoreEntry(
    seed: Int = 800,
    byte: UInt8 = 0x80
) throws -> SecretPolicyStoreEntry {
    let scopeID = SecretScopeID(fixtureUUID(seed))
    let generationID = SecretGenerationID(fixtureUUID(seed + 1))
    let credentialID = fixtureCredentialID(seed + 2)
    let activeCredential = try policyEntryCredential(
        deviceID: TrustedDeviceID(fixtureUUID(seed + 5)),
        credentialID: credentialID,
        byte: byte
    )
    let revokedCredential = try policyEntryCredential(
        deviceID: TrustedDeviceID(fixtureUUID(seed + 6)),
        credentialID: fixtureCredentialID(seed + 6),
        byte: byte &+ 1,
        status: .revoked
    )
    let entryDigester = ProtocolEntryDigester()
    let snapshot = try SecretScopeSnapshot(
        scopeID: scopeID,
        rootRecordID: fixtureUUID(seed + 3),
        memberRecordIDs: [fixtureUUID(seed + 3)],
        snapshotDigest: digest(byte)
    )
    let policy = try SecretPolicyEpoch(
        epoch: 1,
        predecessorPolicyDigest: nil,
        scopeSnapshot: snapshot,
        generationID: generationID,
        authorizedRecipientCredentialIDs: [credentialID],
        trustedDeviceRecordDigests: [
            digest(byte &+ 1),
            digest(byte &+ 6),
        ],
        recoveryRecipient: nil,
        signerCredentialID: credentialID
    )
    let signedPolicy = try SignedSecretPolicyEpoch(
        recordDigest: digest(byte &+ 2),
        policy: policy,
        signature: Data([byte &+ 2])
    )
    let payload = try SealedPayload(
        recordDigest: digest(byte &+ 3),
        scopeID: scopeID,
        scopeSnapshotDigest: snapshot.snapshotDigest,
        policyEpoch: 1,
        policyDigest: signedPolicy.recordDigest,
        generationID: generationID,
        formatVersion: 1,
        ciphertextBytes: Data([byte &+ 3])
    )
    let envelope = try RecipientKeyEnvelope(
        recordDigest: digest(byte &+ 4),
        scopeID: scopeID,
        scopeSnapshotDigest: snapshot.snapshotDigest,
        policyEpoch: 1,
        policyDigest: signedPolicy.recordDigest,
        generationID: generationID,
        recipientCredentialID: credentialID,
        formatVersion: 1,
        wrappedKeyBytes: Data([byte &+ 4])
    )
    let records = try SecretControlRecords(
        state: .staged,
        signedPolicy: signedPolicy,
        sealedPayload: payload,
        recipientEnvelopes: [envelope],
        recoveryEnvelope: nil,
        purgeRequirements: [],
        purgeReceipts: [],
        recoveryAuthorization: nil
    )
    let commit = try SecretTransitionCommit(
        recordDigest: digest(byte &+ 5),
        scopeID: scopeID,
        policyEpoch: 1,
        predecessorCommitDigest: nil,
        policyDigest: signedPolicy.recordDigest,
        scopeSnapshotDigest: snapshot.snapshotDigest,
        generationID: generationID,
        sealedPayloadDigest: payload.recordDigest,
        recipientEnvelopeDigests: [envelope.recordDigest],
        recoveryEnvelopeDigest: nil,
        purgeRequirementDigests: [],
        purgeReceiptDigests: [],
        recoveryAuthorizationDigest: nil,
        signerCredentialID: credentialID,
        signature: Data([byte &+ 5])
    )
    let trustRecords = [
        try DeviceTrustRecord(
            recordDigest: digest(byte &+ 1),
            credentialDigest: entryDigester.digest(
                canonicalBytes: activeCredential.canonicalBytes()
            ),
            deviceID: activeCredential.deviceID,
            credentialID: credentialID,
            trustState: .trusted,
            effectivePolicyEpoch: 1
        ),
        try DeviceTrustRecord(
            recordDigest: digest(byte &+ 6),
            credentialDigest: entryDigester.digest(
                canonicalBytes: revokedCredential.canonicalBytes()
            ),
            deviceID: revokedCredential.deviceID,
            credentialID: revokedCredential.credentialID,
            trustState: .revoked,
            effectivePolicyEpoch: 1
        ),
    ]
    return try SecretPolicyStoreEntry(
        commit: commit,
        records: records,
        credentials: [activeCredential, revokedCredential],
        trustRecords: trustRecords,
        digester: entryDigester
    )
}

struct ProtocolEntryDigester: SecretSyncDigesting {
    func digest(canonicalBytes: Data) throws -> SecretRecordDigest {
        var bytes = [UInt8](repeating: 0, count: SecretRecordDigest.byteCount)
        for (index, byte) in canonicalBytes.enumerated() {
            let slot = index % bytes.count
            bytes[slot] = bytes[slot] &+ byte &+ UInt8(truncatingIfNeeded: index)
        }
        return try SecretRecordDigest(bytes: Data(bytes))
    }
}

func authoritativeSnapshotFixture(
    for entry: SecretPolicyStoreEntry
) throws -> SecretControlSnapshot {
    try SecretControlSnapshot(
        commit: entry.commit,
        records: entry.records.committedCopy(),
        trustedDeviceRecords: entry.trustRecords
    )
}

private func fixtureUUID(_ suffix: Int) -> UUID {
    UUID(
        uuidString: String(
            format: "00000000-0000-0000-0000-%012d",
            suffix
        )
    )!
}
