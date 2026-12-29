import Testing
import Foundation
import CorpusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateLib
import SubstrateTypes
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

/// Tests for GeniusLocusKit's composed Merkle snapshot, which writes
/// both LocusKit (node-tree) and CorpusKit (content-hash) attestations
/// into a single atomic snapshot.
@Suite("Merkle composition")
struct MerkleCompositionTests {

    private func makeStorage() -> InMemoryStorage {
        let config = EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
        )
        return InMemoryStorage(configuration: config)
    }

    /// Composed snapshot without a registered Corpus falls back to
    /// LocusKit-only attestations — same as calling Estate.createSnapshot
    /// directly. No corpus attestations appear.
    @Test
    func composedSnapshotWithoutCorpusMatchesLocusOnly() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-A")
        let storage = makeStorage()

        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let snapshot = try await kit.createComposedSnapshot(
            for: handle,
            label: "locus-only",
            now: now
        )

        #expect(snapshot.label == "locus-only")
        // LocusKit attestations: estate root + default wings (3).
        // No corpus attestations should be present.
        let attestations = try await SnapshotRegistryOps.attestations(
            rowStore: storage.rowStore,
            snapshotId: snapshot.snapshotId
        )
        let corpusKinds = attestations.filter {
            $0.subjectKind == "corpus_index" || $0.subjectKind == "corpus_index_global"
        }
        #expect(corpusKinds.isEmpty)

        // Verify LocusKit attestations are present.
        let estateAtts = attestations.filter { $0.subjectKind == "estate" }
        #expect(estateAtts.count == 1)
    }

    /// With a registered Corpus containing an indexed drawer, the composed
    /// snapshot includes per-corpus and global corpus attestations alongside
    /// the LocusKit node-tree attestations.
    @Test
    func composedSnapshotWithCorpusIncludesBothKits() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-B")
        let estateStorage = makeStorage()

        _ = try await LocusKit.Estate.create(storage: estateStorage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: estateStorage, owner: owner, now: fixedReferenceTime)

        // Capture one drawer and index it in the estate's attached Corpus.
        let ingestNow = Date(timeIntervalSince1970: 1_700_000_000)
        let drawer = try await kit.capture(handle, CaptureFrame(
            content: "Hello world corpus content", channel: .typed, room: "merkle-tests",
            latticeAnchor: .udc("000"), addedBy: "merkle-tests", embeddingModelID: "test-model-v1"),
            now: ingestNow)
        let corpus = try await attachedCorpus(kit, handle)
        #expect(try await corpus.indexContent(id: drawer.id, now: ingestNow))
        try await kit.registerCorpus(corpus, for: handle)

        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let snapshot = try await kit.createComposedSnapshot(
            for: handle,
            label: "composed",
            now: now
        )

        let attestations = try await SnapshotRegistryOps.attestations(
            rowStore: estateStorage.rowStore,
            snapshotId: snapshot.snapshotId
        )

        // LocusKit attestations present.
        let estateAtts = attestations.filter { $0.subjectKind == "estate" }
        #expect(estateAtts.count == 1)

        // Shared-content 1.1: the engine attests derived-index COVERAGE —
        // the canonical (revision, digest) each ID's derived rows reflect —
        // and never builds a second content Merkle hierarchy.
        let corpusAtts = attestations.filter { $0.subjectKind == "corpus_index" }
        #expect(corpusAtts.count == 1)
        #expect(corpusAtts.first?.subjectId == drawer.id)
        #expect(corpusAtts.first?.merkleRoot
            == CorpusContentDigest.digest("Hello world corpus content"))

        // Global coverage attestation over the sorted per-content rows.
        let globalAtts = attestations.filter { $0.subjectKind == "corpus_index_global" }
        #expect(globalAtts.count == 1)
        #expect(globalAtts.first?.merkleRoot != MerkleRoot.empty.hexString)
    }
}
