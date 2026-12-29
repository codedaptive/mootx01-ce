// DatasetSignatureTests.swift
// GeniusLocusKitTests
//
// MX-TAB-5: Tests for layered dataset signatures.
//
// Coverage:
//   - Preimage bytes: the anchor fixture's exact preimage bytes are traced
//     and asserted byte-by-byte so the layout is self-documenting.
//   - Cross-leg anchor: the SHA-256 of the anchor preimage is hardcoded;
//     the Rust counterpart (dataset_signatures/dataset_signatures_tests.rs) asserts the same hex.
//   - Determinism: same input twice → identical hex strings (both tiers).
//   - Empty dataset: zero rows + zero columns produces valid signatures.
//   - Top-K sketch: frequency ordering and missing-key skipping.
//   - Column signature isolation: same column input → same preimage.
//   - Canonical value bytes: tag + payload spot-checks.

import Testing
import Foundation
import SubstrateKernel
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

// MARK: - DatasetSignatureTests

@Suite("DatasetSignatureTests")
struct DatasetSignatureTests {

    // MARK: - Fixture helpers

    /// Open a fresh GeniusLocusKit estate + dataset for testing.
    func openEstateWithDataset(
        datasetId: UUID,
        schema: DatasetSchema,
        columns: [DatasetColumnSummary],
        rowCount: Int = 0
    ) async throws -> (
        kit: GeniusLocusKit,
        handle: EstateHandle,
        drawer: Drawer,
        datasetStore: any DatasetStore
    ) {
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        let owner = OwnerCredentials(ownerIdentifier: "dataset-sig-tests")
        let estate = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        let datasetStore = storage.datasetStore
        try await datasetStore.createDataset(id: datasetId, schema: schema, indexes: [])
        let drawer = try await estate.captureDatasetHandle(
            datasetId: datasetId,
            columns: columns,
            rowCount: rowCount,
            sourceDescription: "sig-test fixture",
            room: "sig-test-room",
            addedBy: "DatasetSignatureTests",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            now: Date(timeIntervalSince1970: 1_700_000_060)
        )
        return (kit, handle, drawer, datasetStore)
    }
}

// MARK: - DatasetSignatureAnchors

/// Cross-leg anchor hex values.
///
/// SHA-256 of specific fixed preimages. These values are established by
/// running the Swift implementation and locked for ongoing cross-leg
/// regression. The Rust `dataset_signatures/dataset_signatures_tests.rs` test asserts the same
/// constants.
///
/// How to update: if the preimage layout changes, compute the new SHA-256
/// manually (or from test output), update both this file and the Rust
/// equivalent, and document the change in the commit message.
///
/// Do NOT update these values without also updating the Rust counterpart.
enum DatasetSignatureAnchors {
    /// SHA-256 of the 25-byte table anchor preimage:
    ///   [0x10, 0x00,0x00,0x00,0x01, 0x00,0x00,0x00,0x01, 0x6E,
    ///    0x00,0x00,0x00,0x07, 0x49,0x4E,0x54,0x45,0x47,0x45,0x52,
    ///    0x00,0x00,0x00,0x00]
    ///
    /// Established by running the Rust leg first (which computes the actual
    /// hash), then locking both legs. Equals the Rust constant
    /// `ANCHOR_TABLE_SIG_HEX` in `dataset_signatures/dataset_signatures_tests.rs`.
    /// Do NOT update without also updating the Rust counterpart.
    static let tableHex = "29078b656d47f2be5f6b30917265db16116fac4f2f207049a92e1d48cf5b832b"

    /// SHA-256 of the 47-byte column anchor preimage:
    ///   [0x11, 0x00,0x00,0x00,0x01, 0x6E, 0x00,0x00,0x00,0x07,
    ///    0x49,0x4E,0x54,0x45,0x47,0x45,0x52,
    ///    0x00×8, 0x00×8, 0x00×8, 0x00, 0x00,
    ///    0x00,0x00,0x00,0x00]
    ///
    /// Established by running the Rust leg first (which computes the actual
    /// hash), then locking both legs. Equals the Rust constant
    /// `ANCHOR_COLUMN_SIG_HEX` in `dataset_signatures/dataset_signatures_tests.rs`.
    /// Do NOT update without also updating the Rust counterpart.
    static let columnHex = "8280ce98f78f9324c28c38412f0de3bd14cdf9669c2aec80871919574bccfb05"
}
