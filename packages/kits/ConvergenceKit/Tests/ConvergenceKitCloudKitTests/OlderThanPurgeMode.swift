// OlderThanPurgeMode: which older-than purge statement the fault script fails, for CloudKitOlderThanPurgeAtomicityTests.

/// Which older-than purge statement fails. The query and the by-id delete are
/// the two statements `OutboxStore.deleteMatchingOlderThan` makes on `_ck_outbox`.
enum OlderThanPurgeMode: CaseIterable, Sendable {
    case queryError, deleteError, deleteConstraint
}
