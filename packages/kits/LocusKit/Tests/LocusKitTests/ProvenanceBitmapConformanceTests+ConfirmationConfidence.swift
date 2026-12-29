// ProvenanceBitmapConformanceTests+ConfirmationConfidence.swift
// Raw values and bit positions of the Confirmation (bits 18-23) and Confidence (bits 24-29) provenance fields.
import Foundation
import Testing
@testable import LocusKit

extension ProvenanceBitmapConformanceTests {

    // MARK: - Confirmation (cookbook §2.5 bits 18-23)

    private static let confirmationTable: [(confirmation: LocusKit.Confirmation, expectedRaw: Int)] = [
        (LocusKit.Confirmation.unconfirmed, 0),
        (LocusKit.Confirmation.userConfirmed, 1),
        (LocusKit.Confirmation.automatedConfirmed, 2),
        (LocusKit.Confirmation.peerConfirmed, 3),
        (LocusKit.Confirmation.actuatorConfirmed, 4),
    ]

    @Test("Confirmation raw values match cookbook §2.5")
    func confirmationRawValuesMatchTable() {
        var mismatches: [String] = []
        for entry in Self.confirmationTable {
            if entry.confirmation.rawValue != entry.expectedRaw {
                mismatches.append("Confirmation.\(entry.confirmation) expected raw=\(entry.expectedRaw), got \(entry.confirmation.rawValue)")
            }
        }
        if !mismatches.isEmpty {
            Issue.record(Comment(rawValue: "Confirmation diverges from cookbook §2.5:\n" + mismatches.joined(separator: "\n")))
        }
    }

    @Test("Confirmation field lives at bits 18-23 (cookbook §2.5)")
    func confirmationFieldPosition() {
        for entry in Self.confirmationTable {
            let bitmap = Int64(entry.expectedRaw) << 18
            let drawer = makeDrawer(provenance: bitmap)
            #expect(drawer.confirmation == entry.confirmation,
                "provenance=\(bitmap) (\(entry.expectedRaw) << 18) should decode to \(entry.confirmation)")
        }
    }

    // MARK: - Confidence (cookbook §2.5 bits 24-29, scale-gapped)

    private static let confidenceTable: [(confidence: Confidence, expectedRaw: Int)] = [
        (Confidence.null, 0),
        (Confidence.low, 16),
        (Confidence.medium, 32),
        (Confidence.high, 48),
        (Confidence.verified, 56),
    ]

    @Test("Confidence raw values are scale-gapped per cookbook §2.5")
    func confidenceRawValuesMatchTable() {
        var mismatches: [String] = []
        for entry in Self.confidenceTable {
            if entry.confidence.rawValue != entry.expectedRaw {
                mismatches.append("Confidence.\(entry.confidence) expected raw=\(entry.expectedRaw), got \(entry.confidence.rawValue)")
            }
        }
        if !mismatches.isEmpty {
            Issue.record(Comment(rawValue: "Confidence diverges from cookbook §2.5:\n" + mismatches.joined(separator: "\n")))
        }
    }

    @Test("Confidence field lives at bits 24-29 (cookbook §2.5)")
    func confidenceFieldPosition() {
        for entry in Self.confidenceTable {
            let bitmap = Int64(entry.expectedRaw) << 24
            let drawer = makeDrawer(provenance: bitmap)
            #expect(drawer.confidence == entry.confidence,
                "provenance=\(bitmap) (\(entry.expectedRaw) << 24) should decode to \(entry.confidence)")
        }
    }
}
