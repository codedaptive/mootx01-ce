// ProvenanceBitmapConformanceTests+SensitivityEnrichment.swift
// Raw values and bit positions of the Sensitivity (bits 30-35) and EnrichmentStatus (bits 36-41) provenance fields.
import Foundation
import Testing
@testable import LocusKit

extension ProvenanceBitmapConformanceTests {

    // MARK: - Sensitivity (cookbook §2.5 bits 30-35, scale-gapped)

    private static let sensitivityTable: [(sensitivity: Sensitivity, expectedRaw: Int)] = [
        (Sensitivity.normal, 0),
        (Sensitivity.elevated, 16),
        (Sensitivity.restricted, 32),
        (Sensitivity.secret, 48),
    ]

    @Test("Sensitivity raw values mirror adjective sensitivity per cookbook §2.5")
    func sensitivityRawValuesMatchTable() {
        var mismatches: [String] = []
        for entry in Self.sensitivityTable {
            if entry.sensitivity.rawValue != entry.expectedRaw {
                mismatches.append("Sensitivity.\(entry.sensitivity) expected raw=\(entry.expectedRaw), got \(entry.sensitivity.rawValue)")
            }
        }
        if !mismatches.isEmpty {
            Issue.record(Comment(rawValue: "Sensitivity diverges from cookbook §2.5:\n" + mismatches.joined(separator: "\n")))
        }
    }

    @Test("Sensitivity field lives at bits 30-35 (cookbook §2.5)")
    func sensitivityFieldPosition() {
        for entry in Self.sensitivityTable {
            let bitmap = Int64(entry.expectedRaw) << 30
            let drawer = makeDrawer(provenance: bitmap)
            #expect(drawer.sensitivity == entry.sensitivity,
                "provenance=\(bitmap) (\(entry.expectedRaw) << 30) should decode to \(entry.sensitivity)")
        }
    }

    // MARK: - EnrichmentStatus (cookbook §2.5 bits 36-41)

    private static let enrichmentTable: [(enrichment: EnrichmentStatus, expectedRaw: Int)] = [
        (EnrichmentStatus.none, 0),
        (EnrichmentStatus.qidPending, 1),
        (EnrichmentStatus.qidCompleted, 2),
        (EnrichmentStatus.closureCached, 3),
        (EnrichmentStatus.qidProposed, 4),
    ]

    @Test("EnrichmentStatus raw values match cookbook §2.5 (NEW in v0.6)")
    func enrichmentRawValuesMatchTable() {
        var mismatches: [String] = []
        for entry in Self.enrichmentTable {
            if entry.enrichment.rawValue != entry.expectedRaw {
                mismatches.append("EnrichmentStatus.\(entry.enrichment) expected raw=\(entry.expectedRaw), got \(entry.enrichment.rawValue)")
            }
        }
        if !mismatches.isEmpty {
            Issue.record(Comment(rawValue: "EnrichmentStatus diverges from cookbook §2.5:\n" + mismatches.joined(separator: "\n")))
        }
    }

    @Test("EnrichmentStatus field lives at bits 36-41 (cookbook §2.5)")
    func enrichmentFieldPosition() {
        for entry in Self.enrichmentTable {
            let bitmap = Int64(entry.expectedRaw) << 36
            let drawer = makeDrawer(provenance: bitmap)
            #expect(drawer.enrichmentStatus == entry.enrichment,
                "provenance=\(bitmap) (\(entry.expectedRaw) << 36) should decode to \(entry.enrichment)")
        }
    }
}
