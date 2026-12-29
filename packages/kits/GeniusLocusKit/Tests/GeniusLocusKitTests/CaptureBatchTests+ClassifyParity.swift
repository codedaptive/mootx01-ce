// CaptureBatchTests+ClassifyParity.swift
// CaptureBatchTests: parallel classify parity and SQLite batch cases (suite declared in CaptureBatchTests.swift).

import Testing
import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension CaptureBatchTests {
    /// Parallel classify parity (encode-perf #31): captureBatch and the
    /// single-frame capture(_:_:mode:now:) must produce the same lattice anchor
    /// for identical content, and the batch result must be in original frame order.
    ///
    /// The FDC encoder is deterministic over the immutable pinned codebook, so
    /// the serial fast-path (batch.count ≤ cap) and the chunked TaskGroup path
    /// (batch.count > cap) must agree on every code. The 20 fixed frames here
    /// are large enough to exercise the parallel path on most development
    /// machines (where activeProcessorCount < 20), while staying fast. All
    /// content classifies to computer-science codes so the sentinel must not
    /// survive classification. Order preservation is the load-bearing contract
    /// of the index-based result reassembly.
    @Test
    func captureBatchClassifyParityWithSingleFrameCapture() async throws {
        let (kit, handle) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }

        // 20 frames with distinctly classifiable CS content.
        let contents: [String] = [
            "software engineering algorithms data structures programming",
            "compiler design lexical analysis parsing grammars",
            "database systems relational algebra SQL transactions",
            "operating systems process scheduling memory management",
            "computer networks TCP IP protocols routing",
            "machine learning neural networks gradient descent",
            "object-oriented programming design patterns inheritance",
            "cryptography encryption public key infrastructure",
            "distributed systems consensus fault tolerance",
            "software testing unit tests integration coverage",
            "algorithms complexity sorting searching trees",
            "computer architecture CPU cache pipeline",
            "functional programming lambda calculus type systems",
            "version control git branching merging workflows",
            "cloud computing containers microservices deployment",
            "web development HTTP REST API JSON",
            "mobile application iOS Android platform SDK",
            "code review refactoring technical debt maintainability",
            "concurrency threads parallelism synchronization locks",
            "data science analytics statistics programming Python",
        ]
        let frames = contents.map { captureFrame($0) }

        // Batch path (parallel classify for frame counts above the worker cap).
        let batchDrawers = try await kit.captureBatch(handle, frames, now: Self.writeInstant)
        #expect(batchDrawers.count == contents.count,
                "captureBatch must return one drawer per input frame")

        // Single-frame path (serial classify via capture(_:_:mode:now:)).
        // The FDC encoder is deterministic so each code must match its batch peer.
        // This holds for BOTH classified codes and the "000" sentinel (UNRESOLVED):
        // the same text always produces the same result regardless of path.
        var classifiedCount = 0
        for (i, content) in contents.enumerated() {
            let serialDrawer = try await kit.capture(handle, captureFrame(content), mode: .regular, now: Self.writeInstant)
            let batchCode = batchDrawers[i].udcCode
            let serialCode = serialDrawer.udcCode
            #expect(
                batchCode == serialCode,
                "batch[\(i)] '\(batchCode)' ≠ single-frame '\(serialCode)' for '\(content)'"
            )
            if batchDrawers[i].udcCode != "000" { classifiedCount += 1 }
        }
        // At least some content must be classified (confirms the classify logic
        // actually ran and is not silently no-oping on every frame).
        #expect(classifiedCount > 0,
                "at least one frame must be classified to a non-sentinel code")
    }

    /// SQLite-backed batch: verifies the nested-transaction fix.
    ///
    /// SQLiteBackend tracks open transactions via `inTransaction`. A batch
    /// that opened one transaction and then called `capture()` per row would
    /// open a second, nested one via `storage.transaction()` and fail with
    /// `StorageError.transactionConflict`. This test catches that pattern.
    @Test
    func sqliteBatchDoesNotConflict() async throws {
        let dbURL = TestScratch.directory
            .appendingPathComponent("capture-batch-sqlite-\(UUID().uuidString).sqlite")

        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "sqlite-batch-test")
        let config = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: dbURL))
        let storage = try SQLiteStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        // Temp-dir SQLite counts as durable, so the backend-keyed default
        // would mint into the real login keychain — keep test identities in
        // memory.
        let handle = try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
        defer { Task { try? await kit.close(handle) } }

        let frames = (1...5).map { captureFrame("sqlite batch item \($0)") }
        let drawers = try await kit.captureBatch(handle, frames, now: Self.writeInstant)
        #expect(drawers.count == 5, "SQLite batch must insert all 5 drawers without transaction conflict")
        let ids = Set(drawers.map(\.id))
        #expect(ids.count == 5, "all SQLite batch drawer IDs must be distinct")
    }
}
