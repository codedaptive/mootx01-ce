// ProvenanceTests+BitLayout.swift
// Tests for the provenance bitmap layout on Drawer: the bit-layout round trip and the zero default.

import Foundation
import SubstrateTypes
import Testing
@testable import LocusKit
import SubstrateLib

extension ProvenanceTests {

    // MARK: - 4b. Bit layout round-trip test

    @Test("bit-layout round-trip preserves source_type, confirmation, channel (cookbook §2.5)")
    func bitLayoutRoundTrip() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)

        // Cookbook §2.5 v0.6 layout:
        //   source_type=.observed       (raw 1, bits 0–5)
        //   channel=.mcpAgent           (raw 2, bits 6–11)
        //   confirmation=.userConfirmed (raw 1, bits 18–23)
        // expected = 1 | (2 << 6) | (1 << 18) = 1 + 128 + 262144 = 262273 (0x40081)
        let expected: Int64 = (1) | (2 << 6) | (1 << 18)
        try await store.addDrawer(sampleDrawer(id: "d1", provenance: expected), now: TestInstant.now)

        let loaded = try await store.getDrawer(id: TestStorage.tid("d1"))
        #expect(loaded != nil)
        guard let d = loaded else { return }
        #expect(d.provenance == expected)
        #expect(d.sourceType == .observed)
        #expect(d.confirmation == .userConfirmed)
        #expect(d.channel == .mcpAgent)
        #expect(d.confidence == .null)           // bits 24–29 unset
        #expect(d.sensitivity == .normal)        // bits 30–35 unset
        #expect(d.enrichmentStatus == .none)     // bits 36–41 unset
        #expect(d.isUserConfirmed == true)
    }

    // MARK: - 4c. Default-zero test

    @Test("default provenance=0 maps to v0.6 zero-case defaults (cookbook §2.5)")
    func defaultZeroAxes() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        try await store.addDrawer(sampleDrawer(), now: TestInstant.now)          // provenance defaults to 0

        let loaded = try await store.getDrawer(id: TestStorage.tid("d1"))
        #expect(loaded?.provenance == 0)
        #expect(loaded?.sourceType == .user)         // raw 0 → user (cookbook §2.5 default)
        #expect(loaded?.confirmation == .unconfirmed)
        #expect(loaded?.confidence == .null)         // raw 0 → null
        #expect(loaded?.channel == .uiTyped)         // raw 0 → uiTyped
        #expect(loaded?.sensitivity == .normal)
        #expect(loaded?.enrichmentStatus == EnrichmentStatus.none)
        #expect(loaded?.isUserConfirmed == false)
        // Contested is a State on the adjective bitmap (cookbook §2.3), not a
        // Confirmation, and SourceType has no instruction case.
    }
}
