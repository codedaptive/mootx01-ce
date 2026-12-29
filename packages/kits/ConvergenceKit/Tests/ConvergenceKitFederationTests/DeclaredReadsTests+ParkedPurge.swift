// DeclaredReadsTests: how a tombstone's parked-outbox purge treats the CloudKit side table.

import Testing
import Foundation
@testable import ConvergenceKitFederation
@testable import ConvergenceKit
import SubstrateTypes
import PersistenceKit

extension DeclaredReadsTests {
    // MARK: - The parked-outbox purge after a tombstone (R-1)

    /// The three policies whose tombstone arm runs the parked-outbox purge.
    static let purgingPolicies: [ConflictPolicy] = [.remoteWins, .lastWriterWinsByHLC, .fieldLevelLWW]

    /// On an estate that never ran CloudKit there is no `_ck_outbox` to
    /// purge: a pulled tombstone applies, and no row operation of any kind
    /// reaches `_ck_outbox`.
    @Test("a Federation-only tombstone touches no CloudKit outbox", arguments: purgingPolicies)
    func federationOnlyTombstoneTouchesNoCloudKitOutbox(policy: ConflictPolicy) async throws {
        let raw = try await makeRaw()
        let probe = RowOpProbeStorage(base: raw)
        let engines = try await pairedEngines(policy, family: HyperplaneFamilySpec(seed: 0x5197_10),
                                              raw: raw, receiverStorage: probe)
        let id = UUID()
        try await seedRow(id, in: engines)

        try await deliver(record(id, delete: true, at: 2000), in: engines)
        let receipt = try await engines.receiver.pull()
        #expect((receipt.conflicts, receipt.pulled) == (0, 1), "\(policy): the tombstone applies")
        #expect(try await note(of: id, in: raw) == nil, "\(policy): the row is deleted")
        let outboxCalls = probe.log.calls(on: CKSideSchema.outboxTable)
        #expect(outboxCalls.isEmpty, "\(policy): no row operation reaches _ck_outbox: \(outboxCalls)")
        try await engines.sender.disable(); try await engines.receiver.disable()
    }

    /// A CloudKit ledger at a version other than `CKSideSchema`'s cannot be
    /// attached, older or newer: the tombstone still applies, and the purge is
    /// skipped, so the parked entry stays. The `_ck_*` tables are complete, so
    /// only the ledger version tells this estate apart from a current one.
    @Test("a stale or newer CloudKit ledger skips the parked purge",
          arguments: [CKSideSchema.declaration.version - 1, CKSideSchema.declaration.version + 1])
    func staleCloudKitLedgerSkipsParkedPurge(ledgerVersion: Int) async throws {
        let raw = try await makeRaw()
        try await raw.migrate(to: SchemaDeclaration(
            kitID: CKSideSchema.declaration.kitID, version: ledgerVersion,
            tables: CKSideSchema.declaration.tables, indices: CKSideSchema.declaration.indices, migrations: []))
        #expect(try await raw.currentSchemaVersion(for: CKSideSchema.declaration.kitID) == ledgerVersion)
        #expect(CKSideSchema.declaration.version != ledgerVersion, "the ledger differs from the side schema")
        let engines = try await pairedEngines(.lastWriterWinsByHLC, family: HyperplaneFamilySpec(seed: 0x5197_11),
                                              raw: raw)
        let id = UUID()
        try await seedRow(id, in: engines)
        try await parkOutboxEntry(for: id, in: raw)
        #expect(try await parkedCount(for: id, in: raw) == 1, "the parked entry is planted")

        try await deliver(record(id, delete: true, at: 2000), in: engines)
        let receipt = try await engines.receiver.pull()
        #expect((receipt.conflicts, receipt.pulled) == (0, 1), "ledger \(ledgerVersion): the tombstone applies")
        #expect(try await note(of: id, in: raw) == nil, "ledger \(ledgerVersion): the row is deleted")
        #expect(try await parkedCount(for: id, in: raw) == 1,
                "ledger \(ledgerVersion): the purge is skipped, so the parked entry stays")
        try await engines.sender.disable(); try await engines.receiver.disable()
    }

    /// On a CloudKit-run estate the purge's read of `_ck_outbox` is not
    /// swallowed: when the storage refuses it, the tombstone's pull counts one
    /// conflict.
    @Test("a refused CloudKit outbox purge is counted as a conflict", arguments: purgingPolicies)
    func refusedCloudKitOutboxPurgeIsCountedAsConflict(policy: ConflictPolicy) async throws {
        let raw = try await makeRaw()
        try await CKSideSchema.ensure(storage: raw)
        let outboxQuery = RowOpProbeStorage.Call(table: CKSideSchema.outboxTable, op: .query)
        let probe = RowOpProbeStorage(base: raw, refusing: [outboxQuery])
        let engines = try await pairedEngines(policy, family: HyperplaneFamilySpec(seed: 0x5197_12),
                                              raw: raw, receiverStorage: probe)
        let id = UUID()
        try await seedRow(id, in: engines)

        try await deliver(record(id, delete: true, at: 2000), in: engines)
        let receipt = try await engines.receiver.pull()
        #expect(probe.log.calls(on: CKSideSchema.outboxTable).contains(outboxQuery),
                "\(policy): the purge reached the refused _ck_outbox query")
        #expect((receipt.conflicts, receipt.pulled) == (1, 0), "\(policy): the refused purge read is one conflict")
        try await engines.sender.disable(); try await engines.receiver.disable()
    }

    /// The read of the CloudKit ledger version decides whether the purge
    /// runs. When that read itself fails, the failure is not read as "no
    /// CloudKit": the tombstone's pull counts one conflict.
    @Test("a failed CloudKit ledger version read is surfaced", arguments: purgingPolicies)
    func failedVersionProbeIsSurfaced(policy: ConflictPolicy) async throws {
        let raw = try await makeRaw()
        let probe = RowOpProbeStorage(base: raw)
        let engines = try await pairedEngines(policy, family: HyperplaneFamilySpec(seed: 0x5197_13),
                                              raw: raw, receiverStorage: probe)
        let id = UUID()
        try await seedRow(id, in: engines)
        probe.failSchemaVersionRead(for: CKSideSchema.declaration.kitID,
                                    with: .backendError(underlying: "ledger read failed (probe)"))

        try await deliver(record(id, delete: true, at: 2000), in: engines)
        let receipt = try await engines.receiver.pull()
        #expect((receipt.conflicts, receipt.pulled) == (1, 0), "\(policy): the failed version read is one conflict")
        try await engines.sender.disable(); try await engines.receiver.disable()
    }
}
