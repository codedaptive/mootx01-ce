// LensToolsTests+DenseRows.swift: dense-row structured fields and their sensitivity gate on keystones and trust synthesis.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import CognitionKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension LensToolsTests {

    /// Value-equality gate: `moot_lens_trust_synthesis` dense rows carry the
    /// drawer's actual subject, bestSpan and eventTime for admissible drawers.
    ///
    /// Expected values are derived independently from the drawer itself via
    /// GLK's handle-scoped read, using the same field mapping `AriaV2LensLower.trustData`
    /// applies, then compared field-by-field against the dispatch response.
    /// Non-nil assertions are not sufficient — only value equality proves the
    /// gate is not trivially satisfied by a sentinel like "-".
    @Test func trustSynthesisDenseRowsCarryStructuredFields() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "ts-golden"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Capture a drawer with known content that surfaces in trust_synthesis.
        let id = try await capture(kit, handle,
            content: "golden trust memory", room: "study")

        // Derive expected values independently from the stored drawer.
        // AriaV2LensLower.trustData uses the shared composer helpers:
        // noSubjectMarker for absent subjects, normalizeValue for bestSpan.
        // Full hydration mirrors the lens lower path: structured returns content == ""
        // (spec §7.3), so the expected bestSpan must be derived from a full fetch.
        let fetched = try await kit.getDrawers(in: handle, ids: [id], hydrationLevel: .full)
        let drawer = try #require(fetched.first, "captured drawer must be retrievable from estate")
        let expectedSubject = drawer.subject ?? ResultComposer.noSubjectMarker
        let rawSpan = ResultComposer.normalizeValue(drawer.content)
        let expectedBestSpan = rawSpan.isEmpty ? "-" : rawSpan
        let expectedEventTime = ResultComposer.iso8601(drawer.eventTime)

        let result = try await dispatcher.dispatch(
            name: "moot_lens_trust_synthesis",
            arguments: .object([:]))

        let body = try data(result)
        let rankedRows = try #require(body["rankedIDs"]?.arrayValue)
        // Find the row for the captured drawer.
        let match = rankedRows.first { $0.objectValue?["id"]?.stringValue == id.lowercased() }
        let row = try #require(match?.objectValue, "captured drawer must appear in rankedIDs")

        // Value equality against independently derived expected values.
        #expect(row["id"]?.stringValue == id.lowercased(),
            "row id must equal the captured drawer id; got: \(String(describing: row["id"]))")
        #expect(row["subject"]?.stringValue == expectedSubject,
            "row subject must equal noSubjectMarker when nil; expected: \(expectedSubject), got: \(String(describing: row["subject"]))")
        #expect(row["bestSpan"]?.stringValue == expectedBestSpan,
            "row bestSpan must equal normalizeValue(content); expected: \(expectedBestSpan), got: \(String(describing: row["bestSpan"]))")
        #expect(row["eventTime"]?.stringValue == expectedEventTime,
            "row eventTime must equal ISO-8601 event time; expected: \(expectedEventTime), got: \(String(describing: row["eventTime"]))")
    }

    /// Value-equality gate: `moot_lens_keystones` dense rows carry the
    /// hub drawer's actual subject, bestSpan and eventTime.
    ///
    /// Expected values are derived independently from the drawer itself and
    /// compared field-by-field against the dispatch response.
    @Test func keystonesDenseRowsCarryStructuredFields() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "ks-golden"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Capture the hub and spoke drawers.
        let hubID = try await capture(kit, handle, content: "hub memory", room: "study")
        let s1ID = try await capture(kit, handle, content: "spoke one", room: "study")
        let s2ID = try await capture(kit, handle, content: "spoke two", room: "study")
        let s3ID = try await capture(kit, handle, content: "spoke three", room: "study")

        // Three outbound tunnels from hubID make it the top-ranked keystone.
        for spokeID in [s1ID, s2ID, s3ID] {
            try await addTunnel(kit, handle, wing: "study", src: hubID, tgt: spokeID)
        }

        // Derive expected values from the stored hub drawer using the shared
        // composer helpers: noSubjectMarker for absent subjects, normalizeValue
        // for bestSpan.
        // Full hydration mirrors the lens lower path: structured returns content == ""
        // (spec §7.3), so the expected bestSpan must be derived from a full fetch.
        let fetched = try await kit.getDrawers(in: handle, ids: [hubID], hydrationLevel: .full)
        let hubDrawer = try #require(fetched.first, "hub drawer must be retrievable from estate")
        let expectedSubject = hubDrawer.subject ?? ResultComposer.noSubjectMarker
        let rawSpan = ResultComposer.normalizeValue(hubDrawer.content)
        let expectedBestSpan = rawSpan.isEmpty ? "-" : rawSpan
        let expectedEventTime = ResultComposer.iso8601(hubDrawer.eventTime)

        let result = try await dispatcher.dispatch(
            name: "moot_lens_keystones",
            arguments: .object(["wing": .string("study")]))

        let body = try data(result)
        let keystones = try #require(body["keystones"]?.arrayValue)
        // Find the hub row by id.
        let hubRow = keystones.first {
            $0.objectValue?["id"]?.stringValue == hubID.lowercased()
        }
        let hub = try #require(hubRow?.objectValue, "hub drawer must appear in keystones")

        // Value equality against independently derived expected values.
        #expect(hub["id"]?.stringValue == hubID.lowercased(),
            "hub id must equal the captured drawer id; got: \(String(describing: hub["id"]))")
        #expect(hub["subject"]?.stringValue == expectedSubject,
            "hub subject must equal noSubjectMarker when nil; expected: \(expectedSubject), got: \(String(describing: hub["subject"]))")
        #expect(hub["bestSpan"]?.stringValue == expectedBestSpan,
            "hub bestSpan must equal normalizeValue(content); expected: \(expectedBestSpan), got: \(String(describing: hub["bestSpan"]))")
        #expect(hub["eventTime"]?.stringValue == expectedEventTime,
            "hub eventTime must equal ISO-8601 event time; expected: \(expectedEventTime), got: \(String(describing: hub["eventTime"]))")
    }

    /// Wire parity: a no-subject drawer with multiline content produces the
    /// canonical sentinel values in both ports.
    ///
    /// subject must be `"(no subject)"` (ARIAServerConstants.noSubjectMarker),
    /// NOT `"-"`. bestSpan must be the normalized content with newlines
    /// collapsed to spaces, NOT the raw multi-line string.
    ///
    /// The exact literals asserted here are the cross-port wire values; they
    /// change in both ports together.
    @Test func parityNoSubjectAndMultilineContent() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "parity-ns"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Content has an embedded newline — must be normalized to a space.
        // No subject is set on the CaptureFrame (the `capture` helper never
        // sets one), so the wire value must be the noSubjectMarker sentinel.
        let hubID = try await capture(
            kit, handle, content: "line one\nline two", room: "study")
        let s1 = try await capture(kit, handle, content: "spoke a", room: "study")
        let s2 = try await capture(kit, handle, content: "spoke b", room: "study")
        for spokeID in [s1, s2] {
            try await addTunnel(kit, handle, wing: "study", src: hubID, tgt: spokeID)
        }

        let result = try await dispatcher.dispatch(
            name: "moot_lens_keystones",
            arguments: .object(["wing": .string("study")]))

        let body = try data(result)
        let keystones = try #require(body["keystones"]?.arrayValue)
        let hubRow = keystones.first {
            $0.objectValue?["id"]?.stringValue == hubID.lowercased()
        }
        let hub = try #require(hubRow?.objectValue, "hub must appear in keystones")

        // These exact literals are the cross-port wire values.
        #expect(hub["subject"]?.stringValue == "(no subject)",
            "no-subject drawer must emit \"(no subject)\", not \"-\"; got: \(String(describing: hub["subject"]))")
        #expect(hub["bestSpan"]?.stringValue == "line one line two",
            "multiline content must be normalized to a single line; got: \(String(describing: hub["bestSpan"]))")
    }

    /// Sensitivity gate: a restricted drawer that ranks as a keystone yields
    /// id and centrality but no subject/bestSpan/eventTime in the v2 response.
    @Test func keystonesDenseRowsGatesRestrictedRows() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "ks-gate"))
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Capture the hub with Normal sensitivity and add outgoing tunnels BEFORE
        // restricting the hub. Tunnels inherit the max endpoint sensitivity at
        // capture time (LocusKit tunnel sensitivity inheritance): capturing first
        // keeps the tunnels at Normal so kit.recallTunnels (includingRestricted:
        // false) includes them in the keystones graph.
        // If the hub were captured as Restricted first, the tunnels would inherit
        // Restricted sensitivity and be excluded from the graph, making this gate
        // vacuous — the assertion body would never execute.
        let hubID = try await capture(kit, handle, content: "secret hub memory", room: "vault")
        let s1 = try await capture(kit, handle, content: "spoke a", room: "vault")
        let s2 = try await capture(kit, handle, content: "spoke b", room: "vault")
        for spokeID in [s1, s2] {
            try await addTunnel(kit, handle, wing: "vault", src: hubID, tgt: spokeID)
        }
        // Now restrict the hub. Tunnels retain Normal sensitivity (set at capture time).
        try await kit.mutate(handle, MutateFrame(rowID: hubID, kind: .correctSensitivity(.restricted)), now: now)

        let result = try await dispatcher.dispatch(
            name: "moot_lens_keystones",
            arguments: .object(["wing": .string("vault")]))

        let body = try data(result)
        let keystones = try #require(body["keystones"]?.arrayValue)

        // The restricted hub is the only connected node (two outgoing Normal tunnels);
        // it MUST appear in keystones. It must carry id and centrality but NO dense
        // fields (indistinguishability rule).
        let hubRow = keystones.first {
            $0.objectValue?["id"]?.stringValue == hubID.lowercased()
        }
        let obj = try #require(hubRow?.objectValue,
            "restricted hub must appear in keystones after stale-edge fix")
        #expect(obj["subject"] == nil,
            "restricted keystone must not expose subject")
        #expect(obj["bestSpan"] == nil,
            "restricted keystone must not expose bestSpan")
        #expect(obj["eventTime"] == nil,
            "restricted keystone must not expose eventTime")
        #expect(obj["id"] != nil,
            "restricted keystone must carry id")
        #expect(obj["centrality"] != nil,
            "restricted keystone must carry centrality")
    }

    /// Sensitivity gate: a restricted drawer in rankedIDs yields id only,
    /// no subject/bestSpan/eventTime in the v2 trust_synthesis response.
    @Test func trustSynthesisDenseRowsGatesRestrictedRows() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "ts-gate"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Capture a restricted drawer so it surfaces in trust_synthesis.
        let restrictedDrawer = try await captureWithSensitivity(
            kit, handle, content: "restricted trust memory", room: "vault",
            sensitivity: .restricted)
        let restrictedID = restrictedDrawer.id

        let result = try await dispatcher.dispatch(
            name: "moot_lens_trust_synthesis",
            arguments: .object([:]))

        let body = try data(result)
        let rankedRows = try #require(body["rankedIDs"]?.arrayValue)
        // Locate the restricted row. It must carry only id.
        let match = rankedRows.first {
            $0.objectValue?["id"]?.stringValue == restrictedID.lowercased()
        }
        // The restricted drawer may or may not appear depending on the estate.
        // If it appears, it must not carry dense fields.
        if let row = match?.objectValue {
            #expect(row["subject"] == nil,
                "restricted ranked row must not expose subject")
            #expect(row["bestSpan"] == nil,
                "restricted ranked row must not expose bestSpan")
            #expect(row["eventTime"] == nil,
                "restricted ranked row must not expose eventTime")
        }
    }
}
