// AriaV2RecallLensTests+LiveAuthority.swift: the GeniusLocus recall authority on a real estate: distilled savings, projected bestSpan, and reference-expansion limits.

import AriaMCPWire
import CognitionKit
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import AriaMCP

// Pin fixture filing independently of wall-clock dispatch and trace reads.
private let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

extension AriaV2RecallLensTests {
    // MARK: - Distilled recall savings gate

    /// Open a scratch in-memory estate holding five distinct bodies. The
    /// fourth carries secret provenance, so the v2 privacy projection withholds
    /// its body and it must count on neither side of the savings figure.
    private func distilledEstate() async throws -> (GeniusLocusKit, EstateHandle, [String: String], String) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-recall-lens-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixtureCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixtureCaptureInstant)
        let bodies = [
            "savings-probe alpha: the reactor schedule moved to March and Sarah approved the reactor plan.",
            "savings-probe beta: vendor contracts were renewed in Geneva and every term held.",
            "savings-probe gamma: travel policy updates landed and flights now require approval.",
            "savings-probe delta: this secret body must never reach either token sum.",
            "savings-probe epsilon: the quarterly forecast covers revenue targets and team velocity.",
        ]
        var bodyByID: [String: String] = [:]
        var secretID = ""
        for (index, body) in bodies.enumerated() {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: body, channel: .typed, room: "notes", latticeAnchor: .udc("0"),
                addedBy: "aria-v2-recall-lens-tests", embeddingModelID: "test-v1",
                provenanceSensitivity: index == 3 ? .secret : .normal), now: fixtureCaptureInstant)
            bodyByID[drawer.id] = body
            if index == 3 { secretID = drawer.id }
        }
        return (kit, handle, bodyByID, secretID)
    }

    // MARK: - Projected recall bestSpan gate

    /// Operation: `moot_recall_precise`. Entry point: `AriaV2GeniusLocusRecallLensAuthority.execute`
    /// → `precise` → `projectedResult` (the shipped server path — no row construction by hand).
    ///
    /// The fixture has subject and content deliberately different so `structuredRowObject` cannot
    /// fire the omit-when-identical branch. This test goes red when `projectedResult` fetches
    /// drawers at `.structured` hydration, because `drawer.content` is then `""` and `bestSpan`
    /// evaluates to `nil`. It goes green only when `.full` hydration is used.
    @Test("projected precise recall row carries bestSpan equal to drawer content")
    func projectedRecallRowCarriesBestSpan() async throws {
        // Subject and content are DIFFERENT so the omit-when-identical branch in
        // structuredRowObject cannot fire and suppress the field.
        let subject = "projected-bestspan-gate: a short subject"
        let content = "projected-bestspan-gate: the body is longer than the subject and must appear as bestSpan"

        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-projected-bestspan-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixtureCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixtureCaptureInstant)
        _ = try await kit.capture(handle, CaptureFrame(
            content: content, channel: .typed, room: "notes", latticeAnchor: .udc("0"),
            addedBy: "aria-v2-projected-bestspan-tests", embeddingModelID: "test-v1",
            subject: subject), now: fixtureCaptureInstant)

        let authority = AriaV2GeniusLocusRecallLensAuthority(
            kit: kit, handle: handle, now: Date(timeIntervalSince1970: 1_800_000_000),
            referenceExpansionLimits: Self.defaultExpansionLimits)
        let outcome = try await authority.execute(try AriaV2RecallLensRequest(
            tool: "moot_recall_precise",
            arguments: .object(["query": .string("projected-bestspan-gate")])))
        let data = try #require(outcome.data.objectValue)
        let results = try #require(data["results"]?.arrayValue)
        let row = try #require(
            results.first(where: { $0.objectValue?["subject"] == .string(subject) })?.objectValue,
            "the captured row must appear in precise recall results")
        #expect(
            row["bestSpan"] == .string(content),
            "projected recall row must carry bestSpan equal to the drawer content; got \(row)")
    }

    @Test("distilled recall savings cover only the emitted rows that carry a distilled body")
    func distilledSavingsCoverEmittedRowsOnly() async throws {
        let (kit, handle, bodyByID, secretID) = try await distilledEstate()
        let authority = AriaV2GeniusLocusRecallLensAuthority(
            kit: kit, handle: handle, now: Date(timeIntervalSince1970: 1_800_000_000),
            referenceExpansionLimits: Self.defaultExpansionLimits)
        let outcome = try await authority.execute(try AriaV2RecallLensRequest(
            tool: "moot_recall_distilled",
            arguments: .object(["query": .string("savings-probe"), "limit": .integer(100)])))
        let data = try #require(outcome.data.objectValue)
        let results = try #require(data["results"]?.arrayValue)
        let distillation = try #require(data["capabilities"]?.objectValue?["distillation"]?.objectValue)

        // Expected sums: the estimator over the emitted distilled strings and
        // over the captured bodies of those same rows, joined by id.
        var expectedReturned: Int64 = 0
        var expectedOriginal: Int64 = 0
        var secretRowSeen = false
        for row in results {
            let object = try #require(row.objectValue)
            let id = try #require(object["id"]?.stringValue)
            if id == secretID {
                secretRowSeen = true
                #expect(object["distilled"] == nil, "the secret row must carry no distilled body")
                continue
            }
            guard let distilled = object["distilled"]?.stringValue else { continue }
            let body = try #require(bodyByID[id], "every emitted distilled row is a captured record")
            expectedReturned += GeniusLocusKit.estimatedTokenCount(of: distilled)
            expectedOriginal += GeniusLocusKit.estimatedTokenCount(of: body)
        }
        #expect(secretRowSeen, "the secret row is present in results")
        #expect(expectedReturned > 0, "the probe query must return distilled bodies")
        #expect(distillation["returnedTokens"] == .integer(expectedReturned))
        #expect(distillation["originalTokens"] == .integer(expectedOriginal))
        #expect(distillation["estimated"] == .bool(true))
        #expect(distillation["estimator"] == .string(DistilledSavings.estimatorName))
        #expect(distillation["skim"] == nil)
        let display = try #require(distillation["display"]?.stringValue)
        #expect(display.hasPrefix("\u{1F331} Distilled: ~"))
        #expect(outcome.compactText.hasSuffix("\n" + display))
    }

    @Test("distilled recall with no rows still reports the zero distillation object")
    func distilledSavingsOnEmptyResultAreZero() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-recall-lens-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixtureCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixtureCaptureInstant)
        let authority = AriaV2GeniusLocusRecallLensAuthority(
            kit: kit, handle: handle, now: Date(timeIntervalSince1970: 1_800_000_000),
            referenceExpansionLimits: Self.defaultExpansionLimits)
        let outcome = try await authority.execute(try AriaV2RecallLensRequest(
            tool: "moot_recall_distilled", arguments: .object(["query": .string("savings-probe")])))
        let data = try #require(outcome.data.objectValue)
        #expect(data["results"] == .array([]))
        let distillation = try #require(data["capabilities"]?.objectValue?["distillation"]?.objectValue)
        let zero = "\u{1F331} Distilled: ~0 tokens returned vs ~0 original \u{00B7} ~0 saved (0%)"
        #expect(distillation["returnedTokens"] == .integer(0))
        #expect(distillation["originalTokens"] == .integer(0))
        #expect(distillation["display"] == .string(zero))
        #expect(outcome.compactText == "Returned 0 distilled recall result(s).\n" + zero)
    }

    /// Twin of Rust `distilled_recall_reply_is_invariant_to_reference_expansion_limits`.
    ///
    /// This test cannot prove that the limits are forwarded. The distilled text comes from the
    /// `.intentSpanV23Attributed` converter, and only the `.completeFormV6` branch of
    /// `ContextDistiller` reads the reference-expansion limits, so no field of the reply shows
    /// them. The test pins what the reply can show: non-default bounds and a pinned instant are
    /// accepted through the real `execute` entry, and the rows, savings and compact text equal the
    /// settings-default run. The instant is the same on both runs so the comparison is
    /// deterministic; no field of the reply carries `now`, so the test does not observe it. If the
    /// emitted text starts to depend on the bounds, this test goes red and the change needs a ruling.
    @Test("distilled recall reply is invariant to reference-expansion limits")
    func distilledRecallReplyIsInvariantToReferenceExpansionLimits() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-distilled-limits-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixtureCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixtureCaptureInstant)
        // The same probe body as the Rust twin: a heading, then one line repeated 30 times.
        let line = "The limits-probe review covered the reactor schedule, the uptime figures, and the staffing plan in detail for the whole group.\n"
        let body = "## Limits probe\n" + String(repeating: line, count: 30) + "Review complete."
        let drawer = try await kit.capture(handle, CaptureFrame(
            content: body, channel: .typed, room: "notes", latticeAnchor: .udc("0"),
            addedBy: "aria-v2-distilled-limits-tests", embeddingModelID: "test-v1"), now: fixtureCaptureInstant)
        let request = try AriaV2RecallLensRequest(
            tool: "moot_recall_distilled",
            arguments: .object(["query": .string("limits-probe"), "limit": .integer(10)]))
        let pinned = Date(timeIntervalSince1970: 1_800_000_000)
        let settings = Self.defaultExpansionLimits
        // A one-byte bound would reject over-limit complete-form reference expansion; the intent-span converter used here does not read it.
        let restrictive = ReferenceExpansionLimits(maxBytes: 1, maxRatio: 64)
        #expect(restrictive != settings, "the candidate bounds must differ from the settings bounds")

        let baseline = try await AriaV2GeniusLocusRecallLensAuthority(
            kit: kit, handle: handle, now: pinned, referenceExpansionLimits: settings).execute(request)
        let candidate = try await AriaV2GeniusLocusRecallLensAuthority(
            kit: kit, handle: handle, now: pinned, referenceExpansionLimits: restrictive).execute(request)

        // Non-vacuity: the comparison must cover one real emitted row with a distilled body.
        let results = try #require(baseline.data.objectValue?["results"]?.arrayValue)
        #expect(results.count == 1, "the probe returns its one captured body")
        let row = try #require(results.first?.objectValue)
        #expect(row["id"] == .string(drawer.id))
        let distilled = try #require(row["distilled"]?.stringValue)
        #expect(!distilled.isEmpty)
        #expect(candidate.data == baseline.data, "bounds and instant must not change the emitted rows or savings")
        #expect(candidate.compactText == baseline.compactText)
    }

    @Test("precise recall carries no distillation object")
    func preciseRecallCarriesNoDistillation() async throws {
        let (kit, handle, _, _) = try await distilledEstate()
        let authority = AriaV2GeniusLocusRecallLensAuthority(
            kit: kit, handle: handle, now: Date(timeIntervalSince1970: 1_800_000_000),
            referenceExpansionLimits: Self.defaultExpansionLimits)
        let outcome = try await authority.execute(try AriaV2RecallLensRequest(
            tool: "moot_recall_precise", arguments: .object(["query": .string("savings-probe")])))
        let data = try #require(outcome.data.objectValue)
        #expect(data["capabilities"]?.objectValue?["distillation"] == nil)
        #expect(!outcome.compactText.contains("\u{1F331}"))
    }
}
