import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    // MARK: Tighten-only arrival and the receiver agreement

    @Test("arrival only tightens: a private fact stays private under a held public source, before and after an exportability-only drawer")
    func arrivalNeverWidensExportability() async throws {
        let f = try await fixture()
        // This device holds the source public; the peer made it private and
        // filed a private fact. The drawer, held here, re-grades the facts to
        // private; the arriving fact is already private.
        try await f.estate.mutate(rowID: f.source.id, kind: .correctExportability(.public_), now: filedAt)
        var sentDrawer = try await record(f.storage, "drawers", f.source.id)
        let held = bits(StorageRow(values: sentDrawer), "adjectiveBitmap")
        sentDrawer["adjectiveBitmap"] = .bitmap(held & ~(63 << 12))
        var fact = try await record(f.storage, "kg_facts", Self.active)
        let id = "00000000-0000-4000-8000-00000000f009"
        fact["id"] = .text(id)
        fact["adjectiveBitmap"] = .bitmap(held & ~(63 << 12) & ~63)
        let seam = SensitivityFilteredStorage(wrapping: f.storage, now: TestInstant.clock)
        _ = try await seam.rowStore.insertSync(table: "kg_facts", values: fact)
        #expect(bits(try await row(f.storage, "kg_facts", id), "adjectiveBitmap") >> 12 & 63 == 0, "the fact arrives private")
        let drawer = sentDrawer
        try await seam.transaction(isolation: .serializable) { txn in
            _ = try await txn.rowStore.upsertSync(table: "drawers", values: drawer, conflictColumns: ["id"])
        }
        #expect(bits(try await row(f.storage, "kg_facts", id), "adjectiveBitmap") >> 12 & 63 == 0, "and stays private")
    }

    @Test("arrival only tightens: a fact sent secret under a held normal source stays secret when the drawer never arrives")
    func arrivalNeverLowersSensitivity() async throws {
        let f = try await fixture()
        var fact = try await record(f.storage, "kg_facts", Self.active)
        let id = "00000000-0000-4000-8000-00000000f00a"
        fact["id"] = .text(id)
        let sent = (bits(StorageRow(values: fact), "adjectiveBitmap") & ~(63 << 6)) | (48 << 6)
        fact["adjectiveBitmap"] = .bitmap(sent)
        _ = try await SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock).rowStore
            .insertSync(table: "kg_facts", values: fact)
        #expect(bits(try await row(f.storage, "kg_facts", id), "adjectiveBitmap") >> 6 & 63 == 48)
    }

    @Test("the receiver's adjective agreement: the held source's whole triple, or at least as strict as the artifact")
    func storedAccessAgreement() {
        func adjective(_ sensitivity: Int64, _ exportability: Int64, _ trust: Int64, state: Int64 = 2) -> Int64 {
            (sensitivity << 6) | (exportability << 12) | (trust << 18) | state
        }
        let artifact = adjective(16, 0, 0)
        let source = adjective(32, 0, 4)
        #expect(KGFact.storedAccessAgrees(stored: artifact, artifact: artifact, sourceAdjective: nil))
        // The held source's whole triple (a re-grade).
        #expect(KGFact.storedAccessAgrees(stored: adjective(32, 0, 4), artifact: artifact, sourceAdjective: source))
        // Stricter than the artifact, with or without a held source (arrival).
        #expect(KGFact.storedAccessAgrees(stored: adjective(48, 0, 0), artifact: artifact, sourceAdjective: source))
        #expect(KGFact.storedAccessAgrees(stored: adjective(32, 0, 0), artifact: artifact, sourceAdjective: nil))
        // Laxer than the artifact: refused.
        #expect(!KGFact.storedAccessAgrees(stored: adjective(0, 0, 0), artifact: artifact, sourceAdjective: source))
        // A trust that is neither side's: refused.
        #expect(!KGFact.storedAccessAgrees(stored: adjective(32, 0, 5), artifact: artifact, sourceAdjective: source))
        // A state or high bit that differs: refused.
        #expect(!KGFact.storedAccessAgrees(stored: artifact & ~63, artifact: artifact, sourceAdjective: source))
        #expect(!KGFact.storedAccessAgrees(stored: artifact | (1 << 40), artifact: artifact, sourceAdjective: source))
        // A lax mix of both sides never agrees, I-22 included.
        #expect(!KGFact.storedAccessAgrees(stored: adjective(0, 32, 0), artifact: adjective(0, 0, 0),
                                           sourceAdjective: adjective(32, 32, 0)))
        #expect(!KGFact.storedAccessAgrees(stored: adjective(48, 32, 0), artifact: adjective(48, 0, 0),
                                           sourceAdjective: adjective(0, 32, 0)))
        // Private under a public artifact and a public held source agrees (stricter).
        #expect(KGFact.storedAccessAgrees(stored: adjective(0, 0, 0), artifact: adjective(0, 32, 0),
                                          sourceAdjective: adjective(0, 32, 0)))
        // A stored sensitivity outside the four tiers names no tier, so it
        // agrees only as the artifact's own raw.
        #expect(!KGFact.storedAccessAgrees(stored: adjective(5, 0, 0), artifact: adjective(16, 0, 0), sourceAdjective: nil))
        #expect(!KGFact.storedAccessAgrees(stored: adjective(50, 0, 0), artifact: adjective(48, 0, 0), sourceAdjective: nil))
        #expect(KGFact.storedAccessAgrees(stored: adjective(5, 0, 0), artifact: adjective(5, 0, 0), sourceAdjective: nil))
        // A copy contested by a source re-grade (raw 2) agrees with an accepted
        // artifact (raw 3) when its access agrees; no other state change does.
        let acceptedArtifact = adjective(16, 0, 3, state: 3)
        #expect(KGFact.storedAccessAgrees(stored: adjective(32, 0, 4, state: 2), artifact: acceptedArtifact,
                                          sourceAdjective: adjective(32, 0, 4)))
        #expect(!KGFact.storedAccessAgrees(stored: adjective(0, 0, 3, state: 2), artifact: acceptedArtifact,
                                           sourceAdjective: adjective(32, 0, 4)), "a demoted copy laxer than the artifact")
        #expect(!KGFact.storedAccessAgrees(stored: adjective(16, 0, 3, state: 0), artifact: acceptedArtifact, sourceAdjective: nil))
        #expect(!KGFact.storedAccessAgrees(stored: adjective(16, 0, 3, state: 2), artifact: adjective(16, 0, 3, state: 0),
                                           sourceAdjective: nil), "contested against an active artifact")
    }

    @Test("arrival decodes before it compares: an out-of-range held value never loosens a sent one")
    func arrivalComparesDecodedRanks() {
        // Held exportability 40 decodes private: the fact is filed private, not public.
        #expect(FactSourceRegrade.arrived(sent: 32 << 12, held: 40 << 12) >> 12 & 63 == 0)
        // Held sensitivity 50 ranks as secret: the fact is filed secret (48), not raw 50.
        #expect(FactSourceRegrade.arrived(sent: 48 << 6, held: 50 << 6) >> 6 & 63 == 48)
        // In range: the higher sensitivity, the more private exportability, the held trust.
        let filed = FactSourceRegrade.arrived(sent: (16 << 6) | (32 << 12) | (1 << 18) | 2, held: (32 << 6) | (0 << 12) | (4 << 18))
        #expect(filed == (32 << 6) | (0 << 12) | (4 << 18) | 2)
    }

    @Test("a drawer arriving after its facts never widens them: a private fact stays private under a public drawer, both paths")
    func aDrawerAfterItsFactsNeverWidens() async throws {
        for path in ["upsertSync", "transaction"] {
            let a = try await fixture()
            // The fact record is taken while the source is private, as a fact
            // the peer sent before it made the source public.
            let fact = try await record(a.storage, "kg_facts", Self.active)
            try await a.estate.mutate(rowID: a.source.id, kind: .correctExportability(.public_), now: filedAt)
            let drawer = try await record(a.storage, "drawers", a.source.id)
            #expect(FactSourceRegrade.isPublic(bits(StorageRow(values: drawer), "adjectiveBitmap")))
            let url = TestStorage.tempURL()
            let storageB = TestStorage.sqlite(url)
            _ = try await Estate.create(storage: storageB, owner: OwnerCredentials(ownerIdentifier: "test-owner"),
                now: filedAt)
            let seam = SensitivityFilteredStorage(wrapping: storageB, now: TestInstant.clock)
            _ = try await seam.rowStore.insertSync(table: "kg_facts", values: fact)
            if path == "upsertSync" {
                _ = try await seam.rowStore.upsertSync(table: "drawers", values: drawer, conflictColumns: ["id"])
            } else {
                try await seam.transaction(isolation: .serializable) { txn in
                    _ = try await txn.rowStore.upsertSync(table: "drawers", values: drawer, conflictColumns: ["id"])
                }
            }
            #expect(!FactSourceRegrade.isPublic(bits(try await row(storageB, "kg_facts", Self.active), "adjectiveBitmap")),
                    "\(path): the fact stays private")
        }
    }
}
