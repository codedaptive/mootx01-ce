// Shared test setup for SecretSyncProtocolContractTests: the purge-recording and purge-admission checks.
import Foundation
import Testing
@testable import ConvergenceKit

func expectIdempotentPurgeRecording(
    store: PurgeStoreFake,
    requirement: PurgeRequirement,
    categoryReceipt: PurgeArtifactCategoryReceipt
) async throws {
    #expect(
        try await store.admissionSnapshot(
            for: requirement.targetCredentialID
        ).status == .blocked
    )
    #expect(
        try await store.recordArtifactReceipt(categoryReceipt) == .recorded
    )
    #expect(
        try await store.recordArtifactReceipt(categoryReceipt)
            == .alreadyRecorded(categoryReceipt)
    )
}

func expectPendingPurgeBlocksAdmission(
    _ requirement: PurgeRequirement
) {
    do {
        _ = try PurgeAdmissionSnapshot(
            status: .admitted,
            pendingRequirementDigests: [requirement.recordDigest]
        )
        Issue.record("admission accepted a pending purge requirement")
    } catch let error as SecretSyncInterfaceError {
        #expect(error == .admissionWouldBypassPendingPurge)
    } catch {
        Issue.record("unexpected purge admission error: \(error)")
    }
}
