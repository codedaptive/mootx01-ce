// DeclaredReadsTests: the CloudKit attach decision across overlapping pulls and re-enables.

import Testing
import Foundation
@testable import ConvergenceKitFederation
@testable import ConvergenceKit
import SubstrateTypes
import PersistenceKit

extension DeclaredReadsTests {
    // MARK: - The attach decision across overlapping pulls and re-enables

    /// The two kit-schema calls the purge makes for `CKSideSchema`.
    static let cloudKitVersionRead = RowOpProbeStorage.Call(table: CKSideSchema.declaration.kitID, op: .schemaVersion)
    static let cloudKitAttach = RowOpProbeStorage.Call(table: CKSideSchema.declaration.kitID, op: .openExisting)

    /// A receiver storage on which CloudKit's side schema is at its current version.
    private func cloudKitRunRaw() async throws -> any Storage {
        let raw = try await makeRaw()
        try await CKSideSchema.ensure(storage: raw)
        return raw
    }

    /// Disables the receiver and enables it again on `next`, a storage with no
    /// `_fed_peers` rows, then pairs the sender with the receiver's new
    /// identity so tombstones can reach it there.
    private func reenableReceiver(_ engines: PairedEngines, on next: any Storage, seed: UInt64) async throws {
        try await engines.receiver.disable()
        try await engines.receiver.enable(manifest: manifest(.lastWriterWinsByHLC, version: 1), storage: next)
        try await engines.sender.pair(with: engines.receiver, family: HyperplaneFamilySpec(seed: seed))
    }

    /// Pulls a tombstone for a seeded row on `probe` (over `raw`) with a parked
    /// `_ck_outbox` entry, and checks that the purge attached `CKSideSchema`
    /// on that storage before its first `_ck_outbox` operation and removed the
    /// parked entry.
    private func expectAttachedPurge(in engines: PairedEngines, probe: RowOpProbeStorage, raw: any Storage,
                                     _ label: String) async throws {
        let id = UUID()
        try await seedRow(id, in: engines)
        try await parkOutboxEntry(for: id, in: raw)
        let mark = probe.log.calls.count
        try await deliver(record(id, delete: true, at: 2000), in: engines)
        let receipt = try await engines.receiver.pull()
        #expect((receipt.conflicts, receipt.pulled) == (0, 1), "\(label): the tombstone applies")
        let attachAndOutbox = probe.log.calls.dropFirst(mark).filter {
            $0 == Self.cloudKitAttach || $0.table == CKSideSchema.outboxTable
        }
        #expect(attachAndOutbox.first == Self.cloudKitAttach,
                "\(label): CKSideSchema is attached before the first _ck_outbox operation: \(attachAndOutbox)")
        #expect(try await parkedCount(for: id, in: raw) == 0, "\(label): the parked entry is purged")
    }

    /// A pull whose purge is suspended in the CloudKit ledger read on storage
    /// A, while the receiver is disabled and enabled on storage B, does not
    /// mark B as attached when it resumes and attaches A: B's own purge
    /// attaches `CKSideSchema` on B before it touches B's `_ck_outbox`. The
    /// held pull still applies its tombstone on A.
    @Test("a CloudKit attach in flight across a re-enable does not mark the next storage attached")
    func attachInFlightAcrossReenableDoesNotMarkNextStorage() async throws {
        let rawA = try await cloudKitRunRaw()
        let gate = RowOpProbeStorage.Gate(on: Self.cloudKitVersionRead)
        let probeA = RowOpProbeStorage(base: rawA, gate: gate)
        let engines = try await pairedEngines(.lastWriterWinsByHLC, family: HyperplaneFamilySpec(seed: 0x5197_14),
                                              raw: rawA, receiverStorage: probeA)
        let doomedOnA = UUID()
        try await seedRow(doomedOnA, in: engines)
        try await deliver(record(doomedOnA, delete: true, at: 2000), in: engines)
        let heldPull = Task { try await engines.receiver.pull() }
        await gate.waitUntilReached()

        let rawB = try await cloudKitRunRaw()
        let probeB = RowOpProbeStorage(base: rawB)
        try await reenableReceiver(engines, on: probeB, seed: 0x5197_15)
        gate.open()
        let held = try await heldPull.value
        #expect((held.conflicts, held.pulled) == (0, 1), "the held pull applies its tombstone on A")
        #expect(probeA.log.calls.contains(Self.cloudKitAttach), "the held pull attaches CKSideSchema on A")
        #expect(try await note(of: doomedOnA, in: rawA) == nil, "the row on A is deleted")

        try await expectAttachedPurge(in: engines, probe: probeB, raw: rawB, "storage B")
        try await engines.sender.disable(); try await engines.receiver.disable()
    }

    /// How the storage of the held pull refuses to attach `CKSideSchema`.
    enum HeldAttachRefusal: String, CaseIterable, Sendable {
        /// The CloudKit ledger is newer than the declaration, so no attach is tried.
        case otherLedgerVersion
        /// The ledger is current, and `openExisting` throws `constraintViolation`.
        case refusedOpenExisting
    }

    /// A pull whose purge is suspended in the CloudKit ledger read on storage
    /// A, which then cannot attach `CKSideSchema`, does not turn the purge off
    /// for storage B, enabled while it was suspended: B attaches and purges.
    @Test("a CloudKit attach refusal in flight across a re-enable keeps the next storage's purge",
          arguments: HeldAttachRefusal.allCases)
    func attachRefusalInFlightAcrossReenableKeepsNextPurge(refusal: HeldAttachRefusal) async throws {
        let rawA = try await makeRaw()
        switch refusal {
        case .otherLedgerVersion:
            try await rawA.migrate(to: SchemaDeclaration(
                kitID: CKSideSchema.declaration.kitID, version: CKSideSchema.declaration.version + 1,
                tables: CKSideSchema.declaration.tables, indices: CKSideSchema.declaration.indices, migrations: []))
        case .refusedOpenExisting:
            try await CKSideSchema.ensure(storage: rawA)
        }
        let gate = RowOpProbeStorage.Gate(on: Self.cloudKitVersionRead)
        let probeA = RowOpProbeStorage(base: rawA,
                                       refusing: refusal == .refusedOpenExisting ? [Self.cloudKitAttach] : [],
                                       answering: .constraintViolation, gate: gate)
        let engines = try await pairedEngines(.lastWriterWinsByHLC, family: HyperplaneFamilySpec(seed: 0x5197_16),
                                              raw: rawA, receiverStorage: probeA)
        let doomedOnA = UUID()
        try await seedRow(doomedOnA, in: engines)
        try await deliver(record(doomedOnA, delete: true, at: 2000), in: engines)
        let heldPull = Task { try await engines.receiver.pull() }
        await gate.waitUntilReached()

        let rawB = try await cloudKitRunRaw()
        let probeB = RowOpProbeStorage(base: rawB)
        try await reenableReceiver(engines, on: probeB, seed: 0x5197_17)
        gate.open()
        let held = try await heldPull.value
        #expect((held.conflicts, held.pulled) == (0, 1), "\(refusal): the held pull applies its tombstone on A")

        try await expectAttachedPurge(in: engines, probe: probeB, raw: rawB, "\(refusal): storage B")
        try await engines.sender.disable(); try await engines.receiver.disable()
    }

    /// Two pulls in one enable: the first is suspended in the CloudKit ledger
    /// read while the second reads the ledger, attaches and purges. When the
    /// first resumes it purges without a second attach, so `CKSideSchema` is
    /// attached once in the enable, and both parked entries are purged.
    @Test("overlapping pulls in one enable attach the CloudKit side schema once")
    func overlappingPullsAttachOnce() async throws {
        let raw = try await cloudKitRunRaw()
        let gate = RowOpProbeStorage.Gate(on: Self.cloudKitVersionRead)
        let probe = RowOpProbeStorage(base: raw, gate: gate)
        let engines = try await pairedEngines(.lastWriterWinsByHLC, family: HyperplaneFamilySpec(seed: 0x5197_18),
                                              raw: raw, receiverStorage: probe)
        let first = UUID(), second = UUID()
        try await seedRow(first, in: engines)
        try await seedRow(second, in: engines)
        try await parkOutboxEntry(for: first, in: raw)
        try await parkOutboxEntry(for: second, in: raw)

        try await deliver(record(first, delete: true, at: 2000), in: engines)
        let heldPull = Task { try await engines.receiver.pull() }
        await gate.waitUntilReached()
        try await deliver(record(second, delete: true, at: 2000), in: engines)
        let overlapping = try await engines.receiver.pull()
        #expect((overlapping.conflicts, overlapping.pulled) == (0, 1), "the overlapping pull applies its tombstone")
        gate.open()
        let held = try await heldPull.value
        #expect((held.conflicts, held.pulled) == (0, 1), "the held pull applies its tombstone")

        let attaches = probe.log.calls.filter { $0 == Self.cloudKitAttach }.count
        #expect(attaches == 1, "CKSideSchema is attached once in the enable, not \(attaches) times")
        #expect(try await parkedCount(for: first, in: raw) == 0, "the held pull's parked entry is purged")
        #expect(try await parkedCount(for: second, in: raw) == 0, "the overlapping pull's parked entry is purged")
        try await engines.sender.disable(); try await engines.receiver.disable()
    }
}
