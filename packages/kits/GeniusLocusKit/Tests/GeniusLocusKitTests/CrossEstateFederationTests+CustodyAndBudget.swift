// CrossEstateFederationTests+CustodyAndBudget.swift
// CrossEstateFederationTests: custody modes and the inference budget (suite declared in CrossEstateFederationTests.swift).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
// @testable import LocusKit grants access to Estate internals needed
// for scope-filter tests (e.g. Estate.capture with wing targeting).
@testable import LocusKit

extension CrossEstateFederationTests {
    // MARK: - CustodyMode enforcement (P0 Beta Blocker)

    // MARK: - 15. Mode 1 (mediated) — vault holds key, read succeeds

    /// A mode-1 (mediated) grant reads successfully when the vault holds
    /// the scope key. The vault is populated by `issueGrant`; the key is
    /// retained in memory for the duration of the estate's session.
    /// This test verifies that the custody gate passes for mode-1 when
    /// everything is in order (positive case).
    @Test
    func mediatedGrantVaultHoldsKeyAllowsRead() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-custody-mediated")
        let hA = try await openEstate(in: kit, owner: owner)
        let hB = try await openEstate(in: kit, owner: owner)

        // Mode-1 (mediated) grant: the scope key is retained in the vault.
        _ = try await kit.issueGrant(hB, GrantOptions(
            granteeEstateID: hA.estateUUID,
            scope: .wholeEstate,
            custodyMode: .mediated,
            lifetime: .permanent,
            contentLevel: 0
        ), now: Self.captureNow)
        let dB = try await capture(into: hB, tag: "mediated-key", kit: kit)

        let result = try await kit.federatedRecall(unconfirmedFrame, from: hB, requestedBy: hA, now: Self.captureNow)
        #expect(result.drawers.map(\.id).contains(dB.id),
            "mode-1 (mediated) grant with vault key must allow federated read")
    }

    // MARK: - 16. Mode 2 (handedOver) — offline read succeeds within window

    /// A mode-2 (handedOver) grant allows reads within the grant window
    /// without a vault check. The key was handed to the recipient at issue;
    /// the source imposes no vault check. The expiry check (step 4) covers
    /// the grant window.
    @Test
    func handedOverGrantAllowsReadWithinWindow() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-custody-handedover")
        let hA = try await openEstate(in: kit, owner: owner)
        let hB = try await openEstate(in: kit, owner: owner)

        let issuedAt = Date(timeIntervalSince1970: 1_000_000)
        let expiry = issuedAt.addingTimeInterval(3600)  // 1 hour window
        _ = try await kit.issueGrant(hB, GrantOptions(
            granteeEstateID: hA.estateUUID,
            scope: .wholeEstate,
            custodyMode: .handedOver,
            lifetime: .until(expiry),
            contentLevel: 0
        ), now: issuedAt)
        let dB = try await capture(into: hB, tag: "handedover-key", kit: kit)

        // Read within the window: no vault check required for mode 2.
        let result = try await kit.federatedRecall(
            unconfirmedFrame, from: hB, requestedBy: hA,
            now: issuedAt.addingTimeInterval(1800)
        )
        #expect(result.drawers.map(\.id).contains(dB.id),
            "mode-2 (handedOver) grant must allow read within the grant window")
    }

    // MARK: - InferenceRemainingBudget enforcement (P0 Beta Blocker)

    // MARK: - 18. Budget debits per read and persists across grant store queries

    /// Each `federatedRecall` call debits the authorizing grant's
    /// `inferenceRemainingBudget` by `GeniusLocusKit.budgetDebitPerRead` (0.01).
    /// The debit is persisted to the grants table so subsequent reads see the
    /// reduced budget. This test verifies both the debit amount and persistence.
    @Test
    func budgetDebitsPerReadAndPersists() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-budget-debit")
        let hA = try await openEstate(in: kit, owner: owner)
        let hB = try await openEstate(in: kit, owner: owner)

        let issued = try await kit.issueGrant(hB, grantOptions(to: hA), now: Self.captureNow)
        _ = try await capture(into: hB, tag: "budget-debit", kit: kit)

        // Read the budget before the first federated recall.
        let (storeBefore, _) = try await kit.ensureGrantSurface(for: hB)
        let budgetBefore = try await storeBefore.get(id: issued.grant.id)?
            .grant.inferenceRemainingBudget ?? 0.0
        #expect(budgetBefore == 1.0, "fresh grant must have budget 1.0")

        // Perform one federated recall.
        _ = try await kit.federatedRecall(unconfirmedFrame, from: hB, requestedBy: hA, now: Self.captureNow)

        // Re-read the stored budget; it must have decreased by budgetDebitPerRead.
        let (storeAfter, _) = try await kit.ensureGrantSurface(for: hB)
        let budgetAfter = try await storeAfter.get(id: issued.grant.id)?
            .grant.inferenceRemainingBudget ?? 0.0
        #expect(
            abs(budgetAfter - (1.0 - GeniusLocusKit.budgetDebitPerRead)) < 0.0001,
            "budget after one read must equal 1.0 - budgetDebitPerRead (\(GeniusLocusKit.budgetDebitPerRead)); got \(budgetAfter)"
        )
    }

    // MARK: - 19. Exhausted budget refuses with no content leak

    /// A grant whose `inferenceRemainingBudget` has reached zero refuses all
    /// further reads with `.budgetExhausted`. No drawer content is returned.
    /// This verifies the exhausted budget gate fires before the read executes.
    @Test
    func exhaustedBudgetRefusesWithNoContentLeak() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-budget-exhausted")
        let hA = try await openEstate(in: kit, owner: owner)
        let hB = try await openEstate(in: kit, owner: owner)

        // Issue a grant and then manually set budget to 0.0 via the store
        // to simulate an exhausted grant without running 100 reads.
        let issued = try await kit.issueGrant(hB, grantOptions(to: hA), now: Self.captureNow)
        _ = try await capture(into: hB, tag: "budget-exhausted", kit: kit)

        let (store, _) = try await kit.ensureGrantSurface(for: hB)
        // Debit the full budget (1.0) to exhaust it.
        try await store.debitBudget(id: issued.grant.id, amount: 1.0)

        let thrown = await #expect(throws: GeniusLocusKitError.self) {
            try await kit.federatedRecall(unconfirmedFrame, from: hB, requestedBy: hA, now: Self.captureNow)
        }
        if case .crossEstateReadRefused(_, _, let reason)? = thrown {
            #expect(reason == .budgetExhausted,
                "exhausted budget must refuse with .budgetExhausted")
        } else {
            Issue.record("expected .crossEstateReadRefused, got \(String(describing: thrown))")
        }
    }

    // MARK: - 20. Budget debit is bounded: cannot go below zero

    /// Successive reads debit the budget by `budgetDebitPerRead` each time.
    /// The persisted budget never goes below 0.0 (the `max(0.0, …)` clamp in
    /// `GrantStore.debitBudget`). This test verifies the lower bound.
    @Test
    func budgetDebitClampsAtZero() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-budget-clamp")
        let hA = try await openEstate(in: kit, owner: owner)
        let hB = try await openEstate(in: kit, owner: owner)

        let issued = try await kit.issueGrant(hB, grantOptions(to: hA), now: Self.captureNow)

        // Debit more than the full budget (1.0) in one call.
        let (store, _) = try await kit.ensureGrantSurface(for: hB)
        try await store.debitBudget(id: issued.grant.id, amount: 5.0)

        let budgetAfter = try await store.get(id: issued.grant.id)?
            .grant.inferenceRemainingBudget ?? -999.0
        #expect(budgetAfter >= 0.0,
            "budget must not go below 0.0 after an over-debit; got \(budgetAfter)")
        #expect(budgetAfter == 0.0,
            "budget clamped at 0.0 after over-debit; got \(budgetAfter)")
    }

    // MARK: - 21. Debit-before-check refuses when budget is already zero at debit time

    /// Verifies the CAND-008 debit-before-check posture in `federatedRecall`:
    /// when the budget is exactly zero at the point the debit fires, the read
    /// is refused with `.budgetExhausted` and the pre-debit balance (0.0) is
    /// what the guard sees — NOT a post-debit balance that could be negative.
    ///
    /// This test covers the sequential boundary case for the fix introduced in
    /// Part 4 of c-brain-glk-b. The old check-then-debit pattern had a
    /// two-await reentrancy window at the `federatedRecall` level: a call that
    /// observed budget > 0 at the `store.get` await could proceed to
    /// `store.debitBudget` while a concurrent call slipped in between and
    /// consumed the remaining budget. The fix collapses to a single `debitBudget`
    /// await (returning preBudget) so the gate runs on a value that is
    /// already debited — eliminating the `federatedRecall`-level window.
    ///
    /// NOTE: GrantStore.debitBudget itself has a pre-existing reentrancy window
    /// (read-modify-write across two actor-suspension points). That storage-level
    /// atomicity gap is a known limitation tracked in the c-brain-glk-b BRR and
    /// scoped to a future grant-atomicity change. This test covers the sequenced
    /// boundary that the current code handles: already-zero budget is always refused.
    @Test
    func debitBeforeCheckRefusesWhenBudgetAlreadyZero() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-debit-before-check")
        let hA = try await openEstate(in: kit, owner: owner)
        let hB = try await openEstate(in: kit, owner: owner)

        _ = try await capture(into: hB, tag: "debit-before-check", kit: kit)

        let issued = try await kit.issueGrant(hB, grantOptions(to: hA), now: Self.captureNow)

        // Exhaust the budget fully so preBudget == 0.0 at the next debit.
        let (store, _) = try await kit.ensureGrantSurface(for: hB)
        try await store.debitBudget(id: issued.grant.id, amount: 1.0)

        let budgetAfterExhaust = try await store.get(id: issued.grant.id)?
            .grant.inferenceRemainingBudget ?? -1.0
        #expect(budgetAfterExhaust == 0.0,
            "setup: budget must be exactly 0.0 before the debit-before-check test; got \(budgetAfterExhaust)")

        // With debit-before-check: debitBudget fires, returns preBudget = 0.0,
        // and the guard refuses. With the old check-then-debit: store.get
        // would have seen 0.0 first and refused before the debit — same outcome
        // for the sequential case. The debit-before-check posture matters for
        // the concurrent case where two callers both see budget > 0 before
        // either debit lands; that storage-level gap is tracked separately.
        let thrown = await #expect(throws: GeniusLocusKitError.self) {
            try await kit.federatedRecall(unconfirmedFrame, from: hB, requestedBy: hA, now: Self.captureNow)
        }
        if case .crossEstateReadRefused(_, _, let reason)? = thrown {
            #expect(reason == .budgetExhausted,
                "zero-budget read must be refused with .budgetExhausted; got \(reason)")
        } else {
            Issue.record("expected .crossEstateReadRefused(.budgetExhausted), got: \(String(describing: thrown))")
        }
    }
}
