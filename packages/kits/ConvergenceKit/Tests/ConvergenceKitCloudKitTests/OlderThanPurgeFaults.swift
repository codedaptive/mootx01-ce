// OlderThanPurgeFaults: the armed older-than purge fault script, for CloudKitOlderThanPurgeAtomicityTests.

import ConvergenceKit
import PersistenceKit

// MARK: - Fault script

/// The armed purge fault. Nothing is armed until a test arms it, so setup
/// writes run through the wrapper unharmed.
actor OlderThanPurgeFaults {
    static let constraintDetail = "older-than purge refused (fault)"

    private var armed: OlderThanPurgeMode?
    /// Outbox deletes that still succeed before the armed delete fault fires.
    private var passingDeletes = 0

    /// Arms `mode`. With `passingDeletes` above zero, that many outbox deletes succeed
    /// first, so a purge that matches several candidates can fail on a later one.
    func arm(_ mode: OlderThanPurgeMode, passingDeletes: Int = 0) {
        armed = mode
        self.passingDeletes = passingDeletes
    }

    func disarm() { armed = nil }

    /// Calls that attempt a write to `_ck_change_token`, counted before forwarding.
    private(set) var tokenWriteCount = 0

    func noteWrite(table: String) {
        if table == CKSideSchema.changeTokenTable { tokenWriteCount += 1 }
    }

    func queryFault(table: String, predicate: StoragePredicate?) -> (any Error)? {
        guard armed == .queryError, table == CKSideSchema.outboxTable,
              Self.isTwoClauseConjunction(predicate) else { return nil }
        return OlderThanPurgeFault(operation: .query)
    }

    func deleteFault(table: String) -> (any Error)? {
        guard table == CKSideSchema.outboxTable else { return nil }
        switch armed {
        case .queryError?, nil:
            return nil
        case .deleteError?, .deleteConstraint?:
            if passingDeletes > 0 {
                passingDeletes -= 1
                return nil
            }
            if armed == .deleteError { return OlderThanPurgeFault(operation: .delete) }
            return StorageError.constraintViolation(detail: Self.constraintDetail)
        }
    }

    private static func isTwoClauseConjunction(_ predicate: StoragePredicate?) -> Bool {
        guard case .and(let clauses)? = predicate else { return false }
        return clauses.count == 2
    }
}
