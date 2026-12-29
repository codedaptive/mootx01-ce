// ProvenanceBitmapConformanceTests+SourceTypeChannel.swift
// Raw values and bit positions of the SourceType (bits 0-5) and Channel (bits 6-11) provenance fields.
import Foundation
import Testing
@testable import LocusKit

extension ProvenanceBitmapConformanceTests {

    // MARK: - SourceType (cookbook §2.5 bits 0-5)

    private static let sourceTypeTable: [(source: SourceType, expectedRaw: Int)] = [
        (SourceType.user, 0),
        (SourceType.observed, 1),
        (SourceType.imported, 2),
        (SourceType.canonical, 3),
        (SourceType.derived, 4),
        (SourceType.federationAggregate, 5),
        (SourceType.tierAggregate, 6),
        (SourceType.pairedEstate, 7),
        (SourceType.ambient, 8),
        (SourceType.actuator, 9),
    ]

    @Test("SourceType raw values match cookbook §2.5")
    func sourceTypeRawValuesMatchTable() {
        var mismatches: [String] = []
        for entry in Self.sourceTypeTable {
            if entry.source.rawValue != entry.expectedRaw {
                mismatches.append("SourceType.\(entry.source) expected raw=\(entry.expectedRaw), got \(entry.source.rawValue)")
            }
        }
        if !mismatches.isEmpty {
            Issue.record(Comment(rawValue: "SourceType diverges from cookbook §2.5:\n" + mismatches.joined(separator: "\n")))
        }
    }

    @Test("SourceType field lives at bits 0-5 (cookbook §2.5)")
    func sourceTypeFieldPosition() {
        for entry in Self.sourceTypeTable {
            let drawer = makeDrawer(provenance: Int64(entry.expectedRaw))
            #expect(drawer.sourceType == entry.source,
                "provenance=\(entry.expectedRaw) should decode to \(entry.source)")
        }
    }

    // MARK: - Channel (cookbook §2.5 bits 6-11)

    private static let channelTable: [(channel: Channel, expectedRaw: Int)] = [
        (Channel.uiTyped, 0),
        (Channel.uiVoiced, 1),
        (Channel.mcpAgent, 2),
        (Channel.fileImport, 3),
        (Channel.apiGrounding, 4),
        (Channel.federationInbound, 5),
        (Channel.dreamProposal, 6),
        (Channel.dreamAssociation, 7),
        (Channel.dreamMiningResult, 8),
        (Channel.deviceSensor, 15),
        (Channel.actuatorOutcome, 16),
    ]

    @Test("Channel raw values match cookbook §2.5")
    func channelRawValuesMatchTable() {
        var mismatches: [String] = []
        for entry in Self.channelTable {
            if entry.channel.rawValue != entry.expectedRaw {
                mismatches.append("Channel.\(entry.channel) expected raw=\(entry.expectedRaw), got \(entry.channel.rawValue)")
            }
        }
        if !mismatches.isEmpty {
            Issue.record(Comment(rawValue: "Channel diverges from cookbook §2.5:\n" + mismatches.joined(separator: "\n")))
        }
    }

    @Test("Channel field lives at bits 6-11 (cookbook §2.5)")
    func channelFieldPosition() {
        for entry in Self.channelTable {
            let bitmap = Int64(entry.expectedRaw) << 6
            let drawer = makeDrawer(provenance: bitmap)
            #expect(drawer.channel == entry.channel,
                "provenance=\(bitmap) (\(entry.expectedRaw) << 6) should decode to \(entry.channel)")
        }
    }
}
