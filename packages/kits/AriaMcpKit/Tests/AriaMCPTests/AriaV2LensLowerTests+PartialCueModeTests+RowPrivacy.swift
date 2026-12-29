// AriaV2LensLowerTests+PartialCueModeTests+RowPrivacy.swift: partial-cue result rows: the absent subject and the provenance restricted and secret markers.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import AriaMCP
import SubstrateTypes

extension PartialCueModeTests {
    // MARK: Absent-subject and provenance-marker parity gates

    /// AR_LENS_PARTIAL_CUE_ABSENT_SUBJECT_001
    /// A partial-cue result row for a drawer that has no stored subject must
    /// carry no "subject" key at all. structuredRowObject omits the key
    /// when drawer.subject is nil.
    ///
    /// Drives the shipped path: AriaV2LensLowerService.execute → AriaV2LensLower
    /// partialCueOutcome → ResultComposer.structuredRowObject.
    ///
    /// A NO_SUBJECT_MARKER substitution for the absent subject would break the
    /// wire contract.
    @Test("partial-cue result row omits subject key when drawer has no subject")
    func partialCueRowOmitsSubjectKeyWhenDrawerHasNone() async throws {
        let (kit, handle) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }

        // Anchor: Normal, UDC "004". Not returned in its own cue results.
        let anchor = try await kit.capture(handle, CaptureFrame(
            content: "absent-subject-anchor",
            channel: .typed, room: "cue-mode-test",
            latticeAnchor: .udc("004"), addedBy: "partial-cue-mode-tests",
            embeddingModelID: "test-model-v1"), now: fixtureCaptureInstant)

        // Peer: no subject set, non-empty content, UDC "530" (same structure as
        // anchor so feelsLike score > 0 and the peer appears in results).
        let peer = try await kit.capture(handle, CaptureFrame(
            content: "absent subject peer content",
            channel: .typed, room: "cue-mode-test",
            latticeAnchor: .udc("530"), addedBy: "partial-cue-mode-tests",
            embeddingModelID: "test-model-v1"), now: fixtureCaptureInstant)

        let service = AriaV2LensLowerService(
            authority: AriaV2GeniusLocusLensLowerAuthority(kit: kit, handle: handle),
            context: .init(estateID: handle.estateUUID, now: Date()))
        let request = try AriaV2RecallLensRequest(
            tool: "moot_lens_partial_cue",
            arguments: .object(["anchor_memory_id": .string(anchor.id), "mode": .string("feelsLike")]))
        let response = try await service.execute(request)

        let results = try #require(
            response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["results"]?.arrayValue,
            "results must be an array")

        let peerRow = try #require(
            results.first(where: { $0.objectValue?["id"]?.stringValue == peer.id })?.objectValue,
            "peer must appear in partial_cue results")

        #expect(peerRow["subject"] == nil,
                "row for drawer without subject must not carry subject key; got row: \(peerRow)")
    }

    /// Parity lock: a drawer with provenance sensitivity Restricted and default
    /// adjective sensitivity (Normal) must carry the restricted marker as its
    /// subject and no bestSpan in a partial-cue result row.
    ///
    /// AriaV2RecallLensPrivacy.project decodes drawer.provenance with
    /// Sensitivity.failClosed(provenance:) and, for the restricted tier,
    /// substitutes ResultComposer.restrictedMarker for the subject while
    /// setting bestSpan to nil. The Rust port asserts the same literal marker
    /// string.
    @Test("partial-cue row carries restricted marker as subject and omits bestSpan for provenance-restricted drawer")
    func partialCueProvenanceRestrictedRowHasRestrictedMarker() async throws {
        let (kit, handle) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }

        // Anchor: Normal provenance and adjective, UDC "004".
        let anchor = try await kit.capture(handle, CaptureFrame(
            content: "prov-restricted-cue-anchor",
            channel: .typed, room: "cue-mode-test",
            latticeAnchor: .udc("004"), addedBy: "partial-cue-prov-tests",
            embeddingModelID: "test-model-v1"), now: fixtureCaptureInstant)

        // Peer: provenance=Restricted, adjective=Normal (default).
        // Same UDC as anchor so feelsLike score > 0 and the peer ranks.
        let peer = try await kit.capture(handle, CaptureFrame(
            content: "prov-restricted peer body — must not reach wire",
            channel: .typed, room: "cue-mode-test",
            latticeAnchor: .udc("004"), addedBy: "partial-cue-prov-tests",
            embeddingModelID: "test-model-v1",
            provenanceSensitivity: .restricted), now: fixtureCaptureInstant)

        let service = AriaV2LensLowerService(
            authority: AriaV2GeniusLocusLensLowerAuthority(kit: kit, handle: handle),
            context: .init(estateID: handle.estateUUID, now: Date()))
        let request = try AriaV2RecallLensRequest(
            tool: "moot_lens_partial_cue",
            arguments: .object(["anchor_memory_id": .string(anchor.id), "mode": .string("feelsLike")]))
        let response = try await service.execute(request)

        let results = try #require(
            response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["results"]?.arrayValue,
            "results must be an array")

        let peerRow = try #require(
            results.first(where: { $0.objectValue?["id"]?.stringValue == peer.id })?.objectValue,
            "provenance-restricted peer must appear in partial_cue results")

        // subject must be the restricted marker — literal string so a constant
        // change breaks this test in both ports simultaneously.
        let actualSubject = peerRow["subject"]?.stringValue
        #expect(actualSubject == "[sensitivity: restricted \u{2014} content redacted]",
                "provenance-restricted row subject must be the restricted marker; got: \(String(describing: actualSubject))")
        // Real body content must never appear as bestSpan.
        #expect(peerRow["bestSpan"] == nil,
                "provenance-restricted row must not expose 'bestSpan'; got: \(String(describing: peerRow["bestSpan"]))")
        // id must still be present.
        #expect(peerRow["id"] != nil,
                "provenance-restricted row must carry 'id'")
    }

    /// Parity lock: a drawer with provenance sensitivity Secret and default
    /// adjective sensitivity (Normal) must carry the secret marker as its
    /// subject and no bestSpan in a partial-cue result row.
    ///
    /// AriaV2RecallLensPrivacy.project secret arm:
    /// subject = ResultComposer.secretMarker, bestSpan = nil. The Rust port
    /// asserts the same literal marker string.
    @Test("partial-cue row carries secret marker as subject and omits bestSpan for provenance-secret drawer")
    func partialCueProvenanceSecretRowHasSecretMarker() async throws {
        let (kit, handle) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }

        // Anchor: Normal provenance and adjective, UDC "004".
        let anchor = try await kit.capture(handle, CaptureFrame(
            content: "prov-secret-cue-anchor",
            channel: .typed, room: "cue-mode-test",
            latticeAnchor: .udc("004"), addedBy: "partial-cue-prov-tests",
            embeddingModelID: "test-model-v1"), now: fixtureCaptureInstant)

        // Peer: provenance=Secret, adjective=Normal (default).
        // Same UDC as anchor so feelsLike score > 0 and the peer ranks.
        let peer = try await kit.capture(handle, CaptureFrame(
            content: "prov-secret peer body — must not reach wire",
            channel: .typed, room: "cue-mode-test",
            latticeAnchor: .udc("004"), addedBy: "partial-cue-prov-tests",
            embeddingModelID: "test-model-v1",
            provenanceSensitivity: .secret), now: fixtureCaptureInstant)

        let service = AriaV2LensLowerService(
            authority: AriaV2GeniusLocusLensLowerAuthority(kit: kit, handle: handle),
            context: .init(estateID: handle.estateUUID, now: Date()))
        let request = try AriaV2RecallLensRequest(
            tool: "moot_lens_partial_cue",
            arguments: .object(["anchor_memory_id": .string(anchor.id), "mode": .string("feelsLike")]))
        let response = try await service.execute(request)

        let results = try #require(
            response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["results"]?.arrayValue,
            "results must be an array")

        let peerRow = try #require(
            results.first(where: { $0.objectValue?["id"]?.stringValue == peer.id })?.objectValue,
            "provenance-secret peer must appear in partial_cue results")

        // subject must be the secret marker — literal string so a constant change
        // breaks this test in both ports simultaneously.
        let actualSubject = peerRow["subject"]?.stringValue
        #expect(actualSubject == "[sensitivity: secret \u{2014} content access requires explicit grant]",
                "provenance-secret row subject must be the secret marker; got: \(String(describing: actualSubject))")
        // Real body content must never appear as bestSpan.
        #expect(peerRow["bestSpan"] == nil,
                "provenance-secret row must not expose 'bestSpan'; got: \(String(describing: peerRow["bestSpan"]))")
        // id must still be present.
        #expect(peerRow["id"] != nil,
                "provenance-secret row must carry 'id'")
    }
}
