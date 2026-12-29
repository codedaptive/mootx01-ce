// ProvenanceTests.swift
// The ProvenanceTests suite and its shared helpers. The tests are in ProvenanceTests+BitLayout.swift,
// ProvenanceTests+MutateProvenance.swift and ProvenanceTests+ConfidenceOrdering.swift, one file per behaviour.

import Foundation
import SubstrateTypes
import Testing
@testable import LocusKit
import SubstrateLib

/// Provenance bitmap coverage — axis encoding, default zero,
/// mutation + atomic audit, and Confidence ordering.
/// Each test stands up a fresh temp-directory database so the suite
/// can run in parallel without cross-contamination.
@Suite("ProvenanceTests", .scratchDirectory)
struct ProvenanceTests {

    // MARK: - Test fixture helpers

    private func t(_ epoch: TimeInterval) -> Date {
        Date(timeIntervalSince1970: epoch)
    }

    func makeTempURL() -> URL {
        let name = "locuskit-provenance-test-\(UUID().uuidString).sqlite"
        return TestScratch.directory
            .appendingPathComponent(name)
    }

    func sampleDrawer(
        id: String = "d1",
        provenance: Int64 = 0
    ) -> Drawer {
        Drawer(
            id: TestStorage.tid(id),
            content: "content-\(id)",
            parentNodeId: "test-parent",
            addedBy: "bilby",
            filedAt: t(1_700_000_000),
            embeddingModelID: "minilm-v6",
            provenance: provenance
        )
    }
}
