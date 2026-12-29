import Testing
import Foundation
import SubstrateTypes
import QueueKitSharedTestSupport
@testable import QueueKit

@Suite("Identifier length limit (QUEUEKIT_SPEC § 6)")
final class IdentifierLengthLimitTests: IdentifierLengthFixtures {

    // MARK: - The limit itself

    /// 177 is what the claim name `claim/<32 hex>-<HLC>-<stream>-<job id>`
    /// leaves of NAME_MAX (255) at the widest HLC; the lease temp name of the
    /// longest stream the lease accepts fits too.
    @Test func boundIsTheClaimNameBudget() {
        #expect(Self.combined == 177)
        #expect(QueueIdentifier.maxStreamIDUTF8Bytes == 176)
        let hlc = WireFormat.sortableHLC(Self.widestHLC).utf8.count
        #expect(hlc == 43)
        #expect(FilesystemBackend.claimPrefixLength + hlc + 2 + Self.combined == 255)
        // `.<stream>.drain.lease.tmp.pid-<10-digit pid>-<36-char UUID>`.
        let leaseTemp = 1 + QueueIdentifier.maxStreamIDUTF8Bytes + ".drain.lease.tmp.".utf8.count
            + "pid-".utf8.count + 10 + 1 + 36
        #expect(leaseTemp == 245)
        #expect(leaseTemp <= 255)
    }

    // MARK: - PersistenceKit backend

    /// Every invalid-identifier class of SPEC § 6, as a stream and as a job id,
    /// through `write` and `writeBatch`. Nothing is stored.
    @Test func persistenceKitRefusesEveryInvalidIdentifierClass() async throws {
        let pk = try await makeInMemoryPersistenceKitBackend()
        let invalid = ["", ".", "..", "a/b", "a\\b", "a\u{0}b", "a\u{1F}b", "a\u{7F}b"]
        for bad in invalid {
            for candidate in [job(stream: bad), job(stream: "encode", id: bad)] {
                do {
                    try await pk.write(candidate)
                    Issue.record("write accepted \(candidate.streamID.rawValue.debugDescription) / \(candidate.id.rawValue.debugDescription)")
                } catch { #expect(isInvalidIdentifier(error)) }
                do {
                    _ = try await pk.writeBatch([job(stream: "encode"), candidate])
                    Issue.record("writeBatch accepted \(candidate.streamID.rawValue.debugDescription) / \(candidate.id.rawValue.debugDescription)")
                } catch { #expect(isInvalidIdentifier(error)) }
            }
        }
        #expect(try await pk.pendingCount() == 0)
    }

    /// PersistenceKit builds no file name from an id but applies the same
    /// combined bound, so a job is valid on every backend or on none.
    @Test func persistenceKitRefusesOverLimitStreamAndJobID() async throws {
        let pk = try await makeInMemoryPersistenceKitBackend()
        let combinedOver = job(stream: String(repeating: "s", count: 89), id: String(repeating: "a", count: 89))
        for candidate in [job(stream: overLimitStream), job(stream: "encode", id: overLimitJobID), combinedOver] {
            do {
                try await pk.write(candidate)
                Issue.record("write accepted an over-limit identifier")
            } catch { #expect(isInvalidIdentifier(error)) }
            do {
                _ = try await pk.writeBatch([job(stream: "encode"), candidate])
                Issue.record("writeBatch accepted an over-limit identifier")
            } catch { #expect(isInvalidIdentifier(error)) }
        }
        #expect(try await pk.pendingCount() == 0)
    }

    @Test func persistenceKitAtTheBoundWritesAndDrains() async throws {
        let pk = try await makeInMemoryPersistenceKitBackend()
        let stream = String(repeating: "s", count: 89)
        let atLimit = job(stream: stream, id: String(repeating: "a", count: 88))
        try await pk.write(atLimit)
        let drained = try await pk.drainAvailable(stream: StreamID(rawValue: stream), limit: 10)
        #expect(drained.map(\.job.id) == [atLimit.id])
    }
}
