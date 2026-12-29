import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

/// The S-241 filing contract at store level, on the SQLite and InMemory backends. The
/// test names are the Rust port's names (`rust/tests/s241_legacy_regression_tests.rs`), so
/// the twins pair by name (R-14). The shared file's filing cases run in the first test.
@Suite("S241ProposalFilingTests", .scratchDirectory)
struct S241ProposalFilingTests {

    typealias Backend = S241Fixture.Backend

    /// Every filing case in the shared file: one history edge on the pair, one filing,
    /// the expected answer, and a write only when the answer is created. One pair per
    /// backend serves every case. The filer reads the pair's drawers, their nodes and the
    /// contradiction rows, and writes only a contradiction row, so clearing those rows
    /// before each case gives it the state of a freshly seeded pair.
    @Test(arguments: Backend.allCases)
    func filing_vectors_match_shared_file(_ backend: Backend) async throws {
        let vectors = try S241Fixture.vectors()
        #expect(vectors.version == 1)
        #expect(!vectors.filingCases.isEmpty)
        let pair = try await S241Fixture.pair(backend)
        for c in vectors.filingCases {
            _ = try await pair.store.storage.rowStore.delete(
                table: "tunnels",
                where: .eq(Column(table: "tunnels", name: "kind_id"), .int(Int64(TunnelKind.contradicts.rawValue))))
            let tombstone = try c.tombstonedAtMs.map { try S241Fixture.date(ms: $0) }
            try await pair.store.addTunnel(S241Fixture.edge(
                pair, id: "seed", label: c.storedLabel, raw: c.lifecycleRaw, tombstonedAt: tombstone))
            let request = try S241Fixture.request(
                pair, renewal: c.renewalIdentity, replay: c.replayIdentity,
                decline: S241Fixture.policy(c.policy))
            let outcome = try await pair.store.fileAtomicConflictProposal(request, now: S241Fixture.filedNow)
            let answer = S241Fixture.describe(outcome)
            #expect(answer == c.expected, "\(backend) \(c.name): expected \(c.expected), got \(answer)")
            let count = try await S241Fixture.contradicts(pair.store).count
            #expect(count == (c.expected == "created" ? 2 : 1), "\(backend) \(c.name): writes only when created")
            if answer == "created" {
                let created = try #require(S241Fixture.tunnel(outcome))
                #expect(created.label == S241Fixture.stored(c.renewalIdentity, replay: c.replayIdentity),
                        "\(backend) \(c.name): the stored label carries the replay marker")
            }
            if answer == "existing" {
                #expect(S241Fixture.tunnel(outcome)?.id == "seed", "\(backend) \(c.name): the seeded edge answers")
            }
        }
    }
}
