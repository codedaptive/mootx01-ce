// AriaV2LensLowerTests+PartialCueModeTests+BestSpan.swift: partial-cue result rows: bestSpan, the cross-port key set, and normalise-before-cut truncation.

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
    // MARK: bestSpan parity gate

    /// AR_LENS_PARTIAL_CUE_BEST_SPAN_001
    /// A partial-cue result row for an admissible drawer whose subject and content
    /// are different must carry bestSpan equal to the normalised content body.
    /// Drives the shipped path: AriaV2LensLowerService.execute → AriaV2LensLower
    /// partialCueOutcome → ResultComposer.structuredS1 → structuredRowObject.
    ///
    /// Fixture: anchor UDC "004" Normal; peer UDC "530" Normal, subject ≠ content.
    /// feelsLike: peer has same structure (Normal) and different concept (UDC "530")
    /// so score > 0 and the peer appears in results.
    /// The omit-if-equal branch does not fire because content != subject after
    /// normalisation. bestSpan must equal the normalised content string.
    @Test("partial-cue result row carries bestSpan equal to normalised content")
    func partialCueRowCarriesBestSpan() async throws {
        let (kit, handle) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }

        // Anchor: Normal sensitivity, UDC "004". Not returned in its own cue results.
        let anchor = try await kit.capture(handle, CaptureFrame(
            content: "partial-cue-span-anchor",
            channel: .typed, room: "cue-mode-test",
            latticeAnchor: .udc("004"), addedBy: "partial-cue-mode-tests",
            embeddingModelID: "test-model-v1"), now: fixtureCaptureInstant)

        // Peer: subject and content are DIFFERENT and both non-empty.
        // These literal strings are the wire contract. Both ports assert the same value.
        let expectedBestSpan = "partial cue best span content distinct from subject"
        let peer = try await kit.capture(handle, CaptureFrame(
            content: expectedBestSpan,
            channel: .typed, room: "cue-mode-test",
            latticeAnchor: .udc("530"), addedBy: "partial-cue-mode-tests",
            embeddingModelID: "test-model-v1",
            subject: "partial cue best span subject"), now: fixtureCaptureInstant)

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

        // Locate the peer row by id; the anchor is not in results.
        let peerRow = try #require(
            results.first(where: { $0.objectValue?["id"]?.stringValue == peer.id })?.objectValue,
            "peer must appear in partial_cue results")

        let actualBestSpan = try #require(
            peerRow["bestSpan"]?.stringValue,
            "peer row must carry bestSpan — Swift partial_cue must hydrate it")
        #expect(actualBestSpan == expectedBestSpan,
                "bestSpan must equal the normalised content body")
    }

    @Test("partial-cue row carries the cross-port key set and SSC facts")
    func partialCueRowKeysAndSSCFactsMatchPortContract() async throws {
        let (kit, handle) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }

        let expectedKeys = ["bestSpan", "eventTime", "id", "room", "score", "sscFacts", "subject"]
        let expectedSSCFacts = "kind: meeting, entity: row parity"
        let anchor = try await kit.capture(handle, CaptureFrame(
            content: "partial-cue-row-contract-anchor",
            channel: .typed, room: "cue-mode-test",
            latticeAnchor: .udc("004"), addedBy: "partial-cue-mode-tests",
            embeddingModelID: "test-model-v1"), now: fixtureCaptureInstant)
        let peer = try await kit.capture(handle, CaptureFrame(
            content: "partial cue row contract content",
            channel: .typed, room: "cue-mode-test",
            latticeAnchor: .udc("530"), addedBy: "partial-cue-mode-tests",
            embeddingModelID: "test-model-v1",
            subject: "partial cue row contract subject"), now: fixtureCaptureInstant)
        _ = try await kit.setSSCFacts(in: handle, expectedSSCFacts, for: peer.id, now: fixtureCaptureInstant)

        let service = AriaV2LensLowerService(
            authority: AriaV2GeniusLocusLensLowerAuthority(kit: kit, handle: handle),
            context: .init(estateID: handle.estateUUID, now: Date()))
        let request = try AriaV2RecallLensRequest(
            tool: "moot_lens_partial_cue",
            arguments: .object(["anchor_memory_id": .string(anchor.id), "mode": .string("feelsLike")]))
        let response = try await service.execute(request)

        let results = try #require(
            response.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["results"]?.arrayValue)
        let peerRow = try #require(
            results.first(where: { $0.objectValue?["id"]?.stringValue == peer.id })?.objectValue)
        #expect(peerRow.keys.sorted() == expectedKeys)
        #expect(peerRow["sscFacts"] == .string(expectedSSCFacts))
    }

    // MARK: Truncation-order parity gates

    /// AR_LENS_PARTIAL_CUE_TRUNCATION_ORDER_001
    /// bestSpan is produced by normalize-then-truncate at 120 grapheme clusters.
    /// The order and unit are visible when content has collapsible whitespace before
    /// the cut point or a multi-scalar emoji exactly at the boundary.
    ///
    /// Fixture: 50 'A's, five newlines, 100 'B's (155 chars).
    ///   normalize first: "AAAA…AAAA BBBB…BBBB" (151 graphemes)
    ///   then cut:        50 A's + space + 69 B's (120 graphemes)
    ///
    /// Drives the shipped path: AriaV2LensLowerService.execute → AriaV2LensLower
    /// partialCueOutcome → ResultComposer.structuredRowObject.
    ///
    /// Port parity: both ports assert the same expected literals.
    @Test("partial-cue bestSpan normalises before the 120-grapheme cut")
    func partialCueRowNormalisesBeforeTruncatingBestSpan() async throws {
        let (kit, handle) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }

        // 50 A's + 5 newlines + 100 B's (155 chars; crosses the 120-char cut).
        let content = String(repeating: "A", count: 50)
            + "\n\n\n\n\n"
            + String(repeating: "B", count: 100)
        // Normalize collapses the newlines, then the cut retains 69 B's.
        let expectedBestSpan = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB"
        // The family emoji is one grapheme cluster despite containing seven scalars.
        let emojiContent = String(repeating: "C", count: 119) + "👨‍👩‍👧‍👦TAIL"
        let expectedEmojiBestSpan = "CCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCC👨‍👩‍👧‍👦"

        // Anchor: Normal, UDC "004".
        let anchor = try await kit.capture(handle, CaptureFrame(
            content: "truncation-order-anchor",
            channel: .typed, room: "cue-mode-test",
            latticeAnchor: .udc("004"), addedBy: "partial-cue-mode-tests",
            embeddingModelID: "test-model-v1"), now: fixtureCaptureInstant)

        // Peer: subject distinct from content so the omit-if-equal branch does
        // not fire and bestSpan reaches the wire.
        let peer = try await kit.capture(handle, CaptureFrame(
            content: content,
            channel: .typed, room: "cue-mode-test",
            latticeAnchor: .udc("530"), addedBy: "partial-cue-mode-tests",
            embeddingModelID: "test-model-v1",
            subject: "truncation order subject"), now: fixtureCaptureInstant)
        let emojiPeer = try await kit.capture(handle, CaptureFrame(
            content: emojiContent,
            channel: .typed, room: "cue-mode-test",
            latticeAnchor: .udc("530"), addedBy: "partial-cue-mode-tests",
            embeddingModelID: "test-model-v1",
            subject: "grapheme boundary subject"), now: fixtureCaptureInstant)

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

        let actualBestSpan = try #require(
            peerRow["bestSpan"]?.stringValue,
            "peer row must carry bestSpan")
        #expect(actualBestSpan == expectedBestSpan,
                "bestSpan must normalize before cutting (50 A's + space + 69 B's); got: \(actualBestSpan)")

        let emojiRow = try #require(
            results.first(where: { $0.objectValue?["id"]?.stringValue == emojiPeer.id })?.objectValue,
            "emoji peer must appear in partial_cue results")
        let actualEmojiBestSpan = try #require(
            emojiRow["bestSpan"]?.stringValue,
            "emoji peer row must carry bestSpan")
        #expect(actualEmojiBestSpan == expectedEmojiBestSpan,
                "bestSpan must retain the complete grapheme at boundary 120; got: \(actualEmojiBestSpan)")
    }

    /// Parity lock: normalization removes leading whitespace before applying the
    /// 120-grapheme cut.
    ///
    /// Fixture: 10 spaces + 115 A's (125 chars total).
    ///   normalize first: leading spaces stripped, leaving 115 A's.
    ///   cut: unchanged because 115 is below the limit.
    ///
    /// Both ports assert the same 115-character literal.
    @Test("partial-cue bestSpan normalises leading whitespace before grapheme cut")
    func partialCueLeadingWhitespaceNormalisesBeforeGraphemeCut() async throws {
        let (kit, handle) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }

        // 10 leading spaces + 115 A's = 125 chars total.
        let content = String(repeating: " ", count: 10) + String(repeating: "A", count: 115)
        let expectedBestSpan = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"

        let anchor = try await kit.capture(handle, CaptureFrame(
            content: "trim-asymmetry-anchor",
            channel: .typed, room: "cue-mode-test",
            latticeAnchor: .udc("004"), addedBy: "partial-cue-trim-tests",
            embeddingModelID: "test-model-v1"), now: fixtureCaptureInstant)

        // Subject is distinct from content so the omit-if-equal branch does not
        // fire and bestSpan reaches the wire.
        let peer = try await kit.capture(handle, CaptureFrame(
            content: content,
            channel: .typed, room: "cue-mode-test",
            latticeAnchor: .udc("530"), addedBy: "partial-cue-trim-tests",
            embeddingModelID: "test-model-v1",
            subject: "trim asymmetry subject"), now: fixtureCaptureInstant)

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

        let actualBestSpan = try #require(
            peerRow["bestSpan"]?.stringValue,
            "peer row must carry bestSpan")
        #expect(actualBestSpan == expectedBestSpan,
                "bestSpan must be 115 A's after normalize-before-cut; got: \(actualBestSpan)")
    }
}
