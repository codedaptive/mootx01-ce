// CommunityEnrichmentTests.swift
//
// Wire-contract tests for the graph and event payloads (moot-mgr store-read leg).
//
//   Community descriptors {id, size, dominantUdcCode} stored by the
//        governor are enriched at the moot-mgr boundary to {id, label, size}
//        via FDC.label(for:); the raw dominantUdcCode never crosses to the browser.
//
// These tests build payloads in memory. The ones that read a started manager's
// store (event projection, eventsPayload, the topology enrichment cache) are in
// the integration target's VizV2ProxyTests.swift.

import Testing
import Foundation
import ObserverSink
import LatticeLib
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - community enrichment at the proxy boundary

struct CommunityEnrichmentTests {

    /// Known codes retain their identity and facts-provided label (MOOT_MGR_SPEC lines 465–468).
    @Test func knownCodeLabelPassesThroughFromFacts() throws {
        let enriched = MootManager.enrichCommunities([
            ARIACommunityDescriptor(id: 0, size: 9, dominantUdcCode: "006")
        ], fdc: FakeFDCFacts(fixedLabel: "L"))
        #expect(enriched.count == 1)
        let community = try #require(enriched.first)
        #expect(community.id == 0)
        #expect(community.size == 9)
        #expect(community.code == "006")
        #expect(community.label == "L")
    }

    @Test("Empty and 000 codes enrich to nil code/label (JSON null)")
    func unknownCodeNullLabel() throws {
        // LatticeLib's FDC tests pin which codes have labels.
        let enriched = MootManager.enrichCommunities([
            ARIACommunityDescriptor(id: 0, size: 2, dominantUdcCode: ""),
            ARIACommunityDescriptor(id: 1, size: 7, dominantUdcCode: "000"),
        ])
        #expect(enriched.count == 2)
        #expect(enriched[0].label == nil)
        #expect(enriched[1].code == nil)
        #expect(enriched[1].label == nil)

        // On the wire the label key is present with an explicit null.
        let obj = try jsonDict(enriched[0])
        #expect(obj.keys.contains("label"))
        #expect(obj["label"] is NSNull)
    }

    @Test("dominantUdcCode crosses as `code` — wire shape is id/code/label/size")
    func dominantUdcCodePassedThrough() throws {
        // The community's classification code crosses the surface on the same
        // basis as /api/lattice (a pure function of the pinned public frame,
        // never memory content); the dashboard derives community colors from
        // its digits. Only the wire key changes: dominantUdcCode → code.
        let enriched = MootManager.enrichCommunities([
            ARIACommunityDescriptor(id: 3, size: 7, dominantUdcCode: "006")
        ])
        let obj = try jsonDict(try #require(enriched.first))
        #expect(Set(obj.keys) == ["id", "code", "label", "size"])
        #expect((obj["id"] as? Int) == 3)
        #expect((obj["code"] as? String) == "006")
        #expect((obj["size"] as? Int) == 7)

        // The ARIA-side key never leaks; empty and 000 codes become explicit nulls.
        let data = try APIJSON.encode(enriched)
        let text = String(data: data, encoding: .utf8) ?? ""
        #expect(!text.contains("dominantUdcCode"))
        let emptied = MootManager.enrichCommunities([
            ARIACommunityDescriptor(id: 4, size: 1, dominantUdcCode: ""),
            ARIACommunityDescriptor(id: 5, size: 1, dominantUdcCode: "000"),
        ])
        let emptyObj = try jsonDict(try #require(emptied.first))
        #expect(emptyObj["code"] is NSNull)
        let rootObj = try jsonDict(try #require(emptied.last))
        #expect(rootObj["code"] is NSNull)
    }

    @Test("StoredGraphPayload descriptors with a missing dominantUdcCode enrich to nil label")
    func missingCodeTolerated() throws {
        let wire = """
        {"nodes":[],"edges":[],"structurePending":false,
         "communities":[{"id":0,"size":4}]}
        """
        let proxy = try JSONDecoder().decode(StoredGraphPayload.self,
                                             from: Data(wire.utf8))
        let enriched = MootManager.enrichCommunities(proxy.communities ?? [])
        #expect(enriched.first?.label == nil)
        #expect(enriched.first?.size == 4)
    }
}
