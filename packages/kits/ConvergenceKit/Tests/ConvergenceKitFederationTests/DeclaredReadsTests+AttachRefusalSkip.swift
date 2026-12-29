import Testing
import Foundation
@testable import ConvergenceKitFederation
@testable import ConvergenceKit
import SubstrateTypes
import PersistenceKit

extension DeclaredReadsTests {
    @Test("a non-layout CloudKit attach refusal skips the parked purge", arguments: [
        RowOpProbeStorage.Refusal.constraintViolation, .featureGated,
    ])
    func pullSkipsPurgeWhenCloudKitAttachIsRefused(refusal: RowOpProbeStorage.Refusal) async throws {
        let raw = try await makeRaw()
        try await CKSideSchema.ensure(storage: raw)
        let probe = RowOpProbeStorage(base: raw, refusing: [Self.cloudKitAttach], answering: refusal)
        let engines = try await pairedEngines(.lastWriterWinsByHLC, family: HyperplaneFamilySpec(seed: 0x5197_19),
                                              raw: raw, receiverStorage: probe)
        let id = UUID()
        try await seedRow(id, in: engines)
        try await parkOutboxEntry(for: id, in: raw)
        try await deliver(record(id, delete: true, at: 2000), in: engines)

        let receipt = try await engines.receiver.pull()
        #expect(probe.log.calls.contains(Self.cloudKitAttach))
        #expect(receipt.conflicts == 0)
        #expect(receipt.pulled == 1)
        #expect(try await parkedCount(for: id, in: raw) == 1)
        #expect(try await note(of: id, in: raw) == nil)
        try await engines.sender.disable(); try await engines.receiver.disable()
    }
}
