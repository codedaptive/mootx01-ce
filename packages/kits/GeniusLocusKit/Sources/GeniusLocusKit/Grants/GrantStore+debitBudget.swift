import Foundation
import PersistenceKit

extension GrantStore {
    /// Debit the inference budget for a grant by `amount`, clamping to zero.
    ///
    /// Persists the updated budget to the `grants` table and returns the
    /// BEFORE-debit value so the caller can determine whether this read was
    /// permitted (preBudget > 0) or over-limit (preBudget <= 0).
    ///
    /// Callers debit BEFORE the access check (debit-before-check posture,
    /// CAND-008): call `debitBudget`, then guard on the returned `preBudget`.
    /// The check and the debit take one await, so actor reentrancy at the
    /// `federatedRecall` level cannot split them.
    ///
    /// NOTE: The debit is not atomic at the storage layer under concurrent
    /// callers that both hold a reference to the same GrantStore actor instance
    /// — the read-modify-write across two `await` suspension points within this
    /// method leaves a reentrancy window at the GrantStore level. Closing that
    /// window requires a row-locking UPDATE statement.
    ///
    /// The debit is a no-op if the grant is absent (the row was revoked and
    /// deleted, which cannot happen through the normal path — the grant table
    /// uses soft-revocation — but the call must not fault on an absent row).
    @discardableResult
    public func debitBudget(id: UUID, amount: Double) async throws -> Double {
        // The pre-debit value is the smallest budget among the copies (both
        // spellings of the id can match), so the debit written to every copy
        // never raises one.
        let copies = try await decoded(try await storage.rowStore.query(
            table: "grants",
            where: .idEq(Column(table: "grants", name: "id"), id)
        ))
        let preBudget = copies.map(\.grant.inferenceRemainingBudget).min() ?? 0.0
        let newBudget = max(0.0, preBudget - amount)
        _ = try await storage.rowStore.update(
            table: "grants",
            values: ["inference_budget": .float(newBudget)],
            where: .idEq(Column(table: "grants", name: "id"), id)
        )
        return preBudget
    }
}
