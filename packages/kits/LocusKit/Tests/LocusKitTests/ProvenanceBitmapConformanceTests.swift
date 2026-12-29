// ProvenanceBitmapConformanceTests.swift
// The provenance-bitmap conformance suite and its shared Drawer builder; the field tests are in ProvenanceBitmapConformanceTests+*.swift.
import Foundation
import Testing
@testable import LocusKit

/// Cookbook §2.5 + §2.8 verification-table conformance gate for the
/// Drawer provenance bitmap constants LocusKit owns: SourceType, Channel,
/// Confirmation, Confidence, Sensitivity and EnrichmentStatus.
///
/// Cookbook §2.8: "Implementations MUST surface this table as an
/// automated conformance test that fails when a source constant
/// deviates from spec." This suite enforces that gate for the
/// provenance layout per cookbook §2.5 v0.6.
@Suite("ProvenanceBitmapConformanceTests", .scratchDirectory)
struct ProvenanceBitmapConformanceTests {

    func makeDrawer(provenance: Int64) -> Drawer {
        Drawer(
            content: "c", parentNodeId: "test-parent", addedBy: "test",
            filedAt: Date(timeIntervalSince1970: 0),
            embeddingModelID: "minilm-v6",
            provenance: provenance
        )
    }
}
