// GLK_COW_02_DisqualifyTests+ReopenAndReason.swift
// GLK_COW_02_DisqualifyTests: DQ6-DQ9, the marker across reopen and the reason rules (suite declared in GLK_COW_02_DisqualifyTests.swift).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension GLK_COW_02_DisqualifyTests {

    // MARK: - DQ6: the marker survives parent close and reopen

    /// The marker lives in the kit's branch registry, not in the estate. After
    /// the parent is closed and reopened on the same kit instance, the branch
    /// looked up by id still carries the reason, promotion into the reopened
    /// handle is still refused, and discard still succeeds.
    @Test
    func markerSurvivesParentCloseAndReopenOnSameInstance() async throws {
        // Built by hand, not through openEstate: the reopen needs the same
        // storage and credentials, which openEstate does not return.
        // InMemoryStorage.close() is a no-op, so reopening on the same storage
        // object is the in-memory equivalent of a close and open cycle.
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let credentials = OwnerCredentials(ownerIdentifier: "test-owner")
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: credentials, now: fixedReferenceTime)

        let branch = try await kit.glkDeriveBranch(name: "dq6-branch", from: handle, now: Self.writeInstant)
        let branchID = branch.branchID
        try await branch.disqualify(reason: lossReason)

        try await kit.close(handle)
        let reopened = try await kit.open(storage: storage, owner: credentials, now: fixedReferenceTime)

        let found = await kit.branchHandle(for: branchID)
        let looked = try #require(found, "the branch registry must still hold the branch after parent reopen")
        #expect(looked.branchID == branchID)
        #expect(looked.isDisqualified)
        #expect(looked.disqualificationReason == lossReason)

        do {
            try await kit.glkPromoteBranch(looked, replacing: reopened, now: Self.writeInstant)
            Issue.record("expected glkPromoteBranch into the reopened parent to refuse the disqualified branch")
        } catch let error as GeniusLocusKitError {
            guard case let .branchDisqualified(id, reason) = error else {
                Issue.record("expected GeniusLocusKitError.branchDisqualified after reopen, got \(error)")
                return
            }
            #expect(id == branchID)
            #expect(reason == lossReason)
        }

        try await looked.discard(now: Self.writeInstant)
        #expect(looked.status == .discarded)
        #expect(!looked.isDisqualified)
    }

    // MARK: - DQ7: an empty or blank reason is refused

    /// `""` and whitespace-only reasons are refused with
    /// `emptyDisqualificationReason`. The branch is left undisqualified.
    @Test
    func disqualifyRefusesEmptyReason() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "dq7-branch", from: handle, now: Self.writeInstant)

        do {
            try await branch.disqualify(reason: "")
            Issue.record("expected disqualify with an empty reason to throw")
        } catch let error as GeniusLocusKitError {
            guard case let .emptyDisqualificationReason(branchID) = error else {
                Issue.record("expected GeniusLocusKitError.emptyDisqualificationReason for the empty reason, got \(error)")
                return
            }
            #expect(branchID == branch.branchID)
        }

        do {
            try await branch.disqualify(reason: "   ")
            Issue.record("expected disqualify with a whitespace-only reason to throw")
        } catch let error as GeniusLocusKitError {
            guard case let .emptyDisqualificationReason(branchID) = error else {
                Issue.record("expected GeniusLocusKitError.emptyDisqualificationReason for the blank reason, got \(error)")
                return
            }
            #expect(branchID == branch.branchID)
        }

        #expect(!branch.isDisqualified, "a refused reason must not mark the branch")
        #expect(branch.disqualificationReason == nil)
    }

    // MARK: - DQ8: a terminal branch cannot be disqualified

    /// Disqualifying a discarded branch throws `branchNotActive` with the
    /// current status. The marker is not set.
    @Test
    func disqualifyRefusesTerminalBranch() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "dq8-branch", from: handle, now: Self.writeInstant)
        try await branch.discard(now: Self.writeInstant)

        do {
            try await branch.disqualify(reason: lossReason)
            Issue.record("expected disqualify on a discarded branch to throw")
        } catch let error as GeniusLocusKitError {
            guard case let .branchNotActive(branchID, status) = error else {
                Issue.record("expected GeniusLocusKitError.branchNotActive, got \(error)")
                return
            }
            #expect(branchID == branch.branchID)
            #expect(status == .discarded)
        }

        #expect(!branch.isDisqualified)
    }

    // MARK: - DQ9: a second disqualify keeps the original reason

    /// A second `disqualify` on an already disqualified branch throws
    /// `branchDisqualified` carrying the ORIGINAL reason. The stored reason is
    /// not overwritten.
    @Test
    func disqualifyTwiceKeepsOriginalReason() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "dq9-branch", from: handle, now: Self.writeInstant)
        try await branch.disqualify(reason: lossReason)

        do {
            try await branch.disqualify(reason: "other")
            Issue.record("expected a second disqualify to throw branchDisqualified")
        } catch let error as GeniusLocusKitError {
            guard case let .branchDisqualified(branchID, reason) = error else {
                Issue.record("expected GeniusLocusKitError.branchDisqualified, got \(error)")
                return
            }
            #expect(branchID == branch.branchID)
            #expect(reason == lossReason, "the error must carry the original reason, not the rejected one")
        }

        #expect(branch.disqualificationReason == lossReason, "the original reason must be retained")
    }
}
