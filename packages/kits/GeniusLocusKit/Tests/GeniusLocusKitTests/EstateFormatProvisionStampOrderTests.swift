// EstateFormatProvisionStampOrderTests.swift
// A refused Step 2a encoder write leaves neither physical store with a format stamp.

import Foundation
import Testing
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import GeniusLocusKitTestSupport

// MARK: - Step 2a write failure leaves no format stamp

/// Provision writes the encoder key (Step 2a) before it stamps the format. A
/// refused Step 2a write must therefore leave both physical stores unstamped.
/// The refusal comes from the storage layer, through the public `provision`
/// call: the source is a new SQLite file behind `ManifestKeyRefusingStorage`,
/// which refuses the `embedding_provider` manifest write, so no fault is planted
/// in the database file. No private helper or seam in the production path is
/// involved.
///
/// Each vector runs a Corpus-wiring kind (`glk` or `corpusOnly`) with the corpus
/// backing either on the source file or on a second file.
struct StampOrderLayout: Sendable, CustomStringConvertible {
    let kind: EstateKind
    /// `true`: the corpus backing is a second SQLite file. `false`: it is the source file.
    let separatePhysicalBacking: Bool

    var description: String {
        "\(kind.rawValue), \(separatePhysicalBacking ? "separate" : "same") physical backing"
    }

    static let all: [StampOrderLayout] = [
        StampOrderLayout(kind: .glk, separatePhysicalBacking: false),
        StampOrderLayout(kind: .glk, separatePhysicalBacking: true),
        StampOrderLayout(kind: .corpusOnly, separatePhysicalBacking: false),
        StampOrderLayout(kind: .corpusOnly, separatePhysicalBacking: true),
    ]
}

/// The text the refused write raises. The typed error's reason carries it, so
/// the test can tell the injected failure from any other failure.
private let stampOrderRefusalMarker = "B1_embedding_provider_write"

/// A plaintext SQLite estate file at `url`. Reopening with the same `estateID`
/// reads the same estate.
private func openStampOrderSQLite(at url: URL, estateID: UUID) throws -> SQLiteStorage {
    try SQLiteStorage(configuration: EstateConfiguration(
        estateID: estateID, backend: .sqlite(url: url, busyTimeout: 5.0)))
}

@Suite("EstateFormatProvisionStampOrder", .scratchDirectory)
struct EstateFormatProvisionStampOrderTests {

    @Test("a refused encoder write leaves neither physical store with a format stamp",
          arguments: StampOrderLayout.all)
    func encoderWriteFailureLeavesNoFormatStamp(layout: StampOrderLayout) async throws {
        let estateID = UUID()
        let owner = OwnerCredentials(ownerIdentifier: "b1-encoder-write-failure")
        let sourceURL = TestScratch.directory
            .appendingPathComponent("b1-source-\(UUID().uuidString).sqlite3")
        let backingURL = TestScratch.directory
            .appendingPathComponent("b1-backing-\(UUID().uuidString).sqlite3")

        // A new source (provisioning is creation only, S-234 R-3), its token read from
        // the path before the storage is built, behind a decorator that refuses
        // the `embedding_provider` manifest write: the only write that meets it
        // is provision's Step 2a.
        let sourceToken = try newEstateDatabase(at: sourceURL)
        let sourceSQLite = try openStampOrderSQLite(at: sourceURL, estateID: estateID)
        let source = ManifestKeyRefusingStorage(
            wrapping: sourceSQLite, key: "embedding_provider", marker: stampOrderRefusalMarker)

        // The separate corpus backing is a second, new SQLite file, with its own
        // token read from its path before its storage is built. Step 2a fails
        // before wiring, so provision never writes to the backing.
        var backing: SQLiteStorage?
        var corpusStorage: EstateBackingStorage?
        if layout.separatePhysicalBacking {
            let backingToken = try newEstateDatabase(at: backingURL)
            let backingSQLite = try openStampOrderSQLite(at: backingURL, estateID: estateID)
            backing = backingSQLite
            corpusStorage = EstateBackingStorage(storage: backingSQLite, newDatabase: backingToken)
        }

        let kit = GeniusLocusKit()
        let params = EstateProvisionParams(
            estateName: "B1 encoder write failure", kind: layout.kind,
            zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
            syncMode: .none, lifetime: .ephemeral)
        var failure: (any Error)?
        do {
            _ = try await kit.provision(newDatabase: sourceToken, storage: source, corpusStorage: corpusStorage,
                                        owner: owner, params: params, now: fixedReferenceTime)
        } catch {
            failure = error
        }
        let thrown = try #require(failure, "provision must fail when the Step 2a write is refused")

        // The typed phase: the verb surface remaps Step 2a's storage error to
        // VerbError, and provision rethrows it unwrapped. The reason carries the
        // refused write's marker.
        let verbError = try #require(thrown as? VerbError)
        if case let .underlyingStorageFailure(verb, errorClass, reason) = verbError {
            #expect(verb == "provisionEmbeddingProvider")
            #expect(errorClass == .backendUnavailable)
            #expect(reason.contains(stampOrderRefusalMarker),
                    "the reason must carry the marker, got \(reason)")
        } else {
            Issue.record("Step 2a must throw VerbError.underlyingStorageFailure, got \(verbError)")
        }
        // Cleanup: the failed provision leaves no estate open.
        #expect(await kit.openEstateCount == 0)
        await backing?.close()

        // Provision closed the source store with its estate, so each physical
        // store is reopened before it is read. The reader throws on a backend
        // fault, which fails the test; it is never read as "no stamp".
        let reopenedSource = try openStampOrderSQLite(at: sourceURL, estateID: estateID)
        #expect(try await EstateFormatStore(storage: reopenedSource).readIfPresent() == nil,
                "a refused Step 2a write must leave the source unstamped")
        await reopenedSource.close()

        if layout.separatePhysicalBacking {
            let reopenedBacking = try openStampOrderSQLite(at: backingURL, estateID: estateID)
            #expect(try await EstateFormatStore(storage: reopenedBacking).readIfPresent() == nil,
                    "a refused Step 2a write must leave the separate backing unstamped")
            await reopenedBacking.close()
        }
    }
}
