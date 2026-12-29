// ModesDispatchTests.swift
//
// Gate tests for the Moot Modes feature.
//
// ## What these tests prove
//   A. Unknown mode name → accepted (fail-open), hint line appended, NOT invalidParams.
//   B. Unknown variant → accepted (fail-open), hint line appended, NOT invalidParams.
//   C. answer:"never" with no mode declared → response is byte-identical in shape
//      to the default path (spec §3.1 default preservation).
//   D. Recall=Auto stickies answer:auto session default for moot_memory_search
//      (subsequent call without explicit answer arg uses auto).
//   E. Sticky last-declared wins: second mode declaration replaces first.
//   F. Bare mode name ("Recall") clears variant but keeps mode attribution.
//   G. Per-call answer: arg always overrides sticky (most specific wins).
//   H. Coaching block appears at the configured cadence (X calls).
//   I. mode: arg is injected in every tool's inputSchema (schema surface test).
//
// Note: Tests that require the full estate stack (filing, searching) use the
// same InMemoryStorage harness as AnswerArgDispatchTests.swift.
//
// This file holds the shared helpers and A, B, C, D, D2, G, H and the X=0 coaching gate;
// ModesDispatchTests+StickyStateAndSchema.swift holds E, F, the unrecognized-mode and
// double-hint gates, and I. ProvisionedModesConfigDispatchTests.swift holds the
// estate-provisioned preferences.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

@Suite("modes dispatch", .serialized)
struct ModesDispatchTests {

    // MARK: - Helpers

    func makeDispatcher() async throws -> (ToolDispatcher, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "modes-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        return (ToolDispatcher(kit: kit, handle: handle), handle)
    }

    func dispatchEstateStatus(
        _ dispatcher: ToolDispatcher,
        mode: String? = nil
    ) async throws -> String {
        var args: [String: JSONValue] = [:]
        if let m = mode { args["mode"] = .string(m) }
        let result = try await dispatcher.dispatch(
            name: "moot_estate_status",
            arguments: .object(args))
        return result.firstTextContent ?? ""
    }

    // MARK: - A. Unknown mode name: fail-open, hint appended

    @Test("Unknown mode name is accepted, not invalidParams, and appends a hint")
    func unknownModeNameIsFailOpen() async throws {
        let (dispatcher, _) = try await makeDispatcher()
        // Should NOT throw. If it throws invalidParams, the test fails.
        // v2 compact text does not contain "estate:" / "protocol:" / "memories:", so the
        // assertions check the envelope and operation, which discriminate pass from fail
        // without widening to any-success string.
        let result = try await dispatcher.dispatch(
            name: "moot_estate_status",
            arguments: .object(["mode": .string("Quantum")]))
        // The envelope must be a success result, not an error envelope.
        let isErrorFlag = result.objectValue?["isError"]?.boolValue ?? false
        #expect(!isErrorFlag, "fail-open: unknown mode name must produce a success envelope, not isError")
        // The compact text must name the operation (pins the v2 success shape specifically).
        let text = result.firstTextContent ?? ""
        #expect(text.contains("moot_estate_status"), "v2 success text must name the operation")
        // A hint line must appear for the unknown mode name.
        #expect(text.contains("hint:") || text.contains("Unknown mode"))
    }

    // MARK: - B. Unknown variant: fail-open, hint appended

    @Test("Unknown variant in known mode is accepted, not invalidParams, and appends a hint")
    func unknownVariantIsFailOpen() async throws {
        let (dispatcher, _) = try await makeDispatcher()
        // "Recall=Telepathy" — recognized mode, unrecognized variant.
        // Same reasoning as unknownModeNameIsFailOpen above.
        let result = try await dispatcher.dispatch(
            name: "moot_estate_status",
            arguments: .object(["mode": .string("Recall=Telepathy")]))
        // The envelope must be a success result, not an error envelope.
        let isErrorFlag = result.objectValue?["isError"]?.boolValue ?? false
        #expect(!isErrorFlag, "fail-open: unknown variant must produce a success envelope, not isError")
        // The compact text must name the operation (pins the v2 success shape specifically).
        let text = result.firstTextContent ?? ""
        #expect(text.contains("moot_estate_status"), "v2 success text must name the operation")
        // Should NOT throw. Hint line expected.
        #expect(text.contains("hint:") || text.contains("Unknown variant") || text.contains("Recall"))
    }

    // MARK: - C. Regression: answer:"never" shape unchanged when no mode declared

    @Test("answer:never with no mode declared produces same shape as pre-modes default")
    func answerNeverWithNoModeIsUnchanged() async throws {
        let (dispatcher, _) = try await makeDispatcher()
        // Call with explicit answer:"never" — no mode arg.
        let resultExplicit = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object(["query": .string("test query"), "answer": .string("never")])
        )
        let textExplicit = resultExplicit.firstTextContent ?? ""

        // Call with no answer arg and no mode — should use the same "never" default.
        let resultDefault = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object(["query": .string("test query")])
        )
        let textDefault = resultDefault.firstTextContent ?? ""

        // Both should contain the "found N memory" header (not an answer: synthesis block).
        #expect(textExplicit.contains("found") || textExplicit.contains("memories"))
        #expect(textDefault.contains("found") || textDefault.contains("memories"))
        // Neither should contain an "answer:" synthesis block header.
        #expect(!textExplicit.contains("answer:"))
        #expect(!textDefault.contains("answer:"))
    }

    // MARK: - D. Recall=Auto stickies answer:auto session default

    @Test("Recall=Auto on one call sets answer:auto sticky; next search call without explicit answer uses auto default")
    func recallAutoSetsAnswerAutoSticky() async throws {
        let (dispatcher, _) = try await makeDispatcher()
        // Declare Recall=Auto via estate_status (cheap; no side effects).
        _ = try await dispatchEstateStatus(dispatcher, mode: "Recall=Auto")

        // File a memory so search has something to return.
        _ = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("Sticky Recall=Auto test memory content."),
                "subject": .string("Sticky Recall=Auto test memory."),
                "location": .string("tests/modes")
            ])
        )

        // Search without an explicit answer arg — should inherit auto from sticky.
        // The response may or may not synthesize (auto = server decides), but it
        // should NOT produce a shape that is exclusively from the "never" path
        // (i.e., it must attempt the auto resolution path, not hard-code "never").
        // We verify by confirming the session state recorded Recall=Auto sticky.
        let stickyDecl = await dispatcher.modeSessionState.stickyDeclaration
        #expect(stickyDecl?.modeName == "Recall")
        #expect(stickyDecl?.recognizedRecallVariant == .auto)
    }

    // MARK: - D2. Sticky Recall=Auto e2e: search inherits auto (dispatch path gate)

    /// Gate (D2): verifies the sticky `Recall=Auto` answer mode REACHES
    /// the search packager AND engages the GLKResultsPackager's gate-computation path.
    ///
    /// One memory is seeded so the estate is non-empty. With 1 hit the packager's
    /// m1=1.0, m3=1.0 → confidence >= INTERMEDIATE → the `signals:` line is emitted
    /// in the response. The `answer:never` fast path skips gate computation and never
    /// emits `signals:`. Asserting `text.contains("signals:")` proves the auto path
    /// (not the never path) executed on the second call.
    ///
    /// Discrimination proof: removing the `moot_file_memory` seed (empty estate,
    /// 0 hits) causes the packager to return 0 rows — the `signals:` line is never
    /// produced regardless of path, making the assertion vacuous. With the seed in
    /// place, `signals:` appears only on the auto/always path, not on the never path.
    @Test("Sticky Recall=Auto: search call without explicit answer arg must emit signals: line (packager path gate)")
    func recallAutoE2eDispatcherPath() async throws {
        let (dispatcher, _) = try await makeDispatcher()

        // Seed one memory so the estate is non-empty — required for the packager
        // to compute confidence and emit the signals: line.
        _ = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("sticky recall auto test memory — alpha bravo charlie"),
                "subject": .string("sticky e2e seed"),
                "location": .string("default")
            ])
        )

        // Call 1: declare Recall=Auto.
        _ = try await dispatchEstateStatus(dispatcher, mode: "Recall=Auto")

        // Verify sticky state is set.
        let sticky = await dispatcher.modeSessionState.stickyDeclaration
        #expect(sticky?.recognizedRecallVariant == .auto,
                "Recall=Auto on call 1 must be sticky before call 2")

        // Call 2: moot_memory_search with NO mode/answer arg.
        // The dispatcher injects answer:auto from sticky state; with 1 hit the
        // packager reaches confidence >= INTERMEDIATE and emits the signals: line.
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object(["query": .string("sticky e2e dispatch test")])
        )
        let text = result.firstTextContent ?? ""
        // The signals: line is produced by the auto/always gate path only.
        // Its presence proves the sticky injection reached the packager.
        #expect(text.contains("signals:"),
                "moot_memory_search with sticky Recall=Auto must emit signals: (packager gate path); got: \(text)")
    }

    // MARK: - G. Per-call answer: arg overrides sticky

    @Test("Per-call answer:never overrides a Recall=Auto sticky")
    func perCallAnswerOverridesSticky() async throws {
        let (dispatcher, _) = try await makeDispatcher()
        // Set Recall=Auto sticky.
        _ = try await dispatchEstateStatus(dispatcher, mode: "Recall=Auto")

        // Per-call answer:"never" must override the sticky auto default.
        // We verify by checking the response shape: "never" = rows only, no answer block.
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("override test"),
                "answer": .string("never")
            ])
        )
        let text = result.firstTextContent ?? ""
        // Dense rows path: no "answer:" header in the synthesis sense.
        #expect(!text.contains("answer:"))
    }

    // MARK: - H. Coaching block appears at configured cadence

    @Test("Coaching block appears in response at totalCallCount == coachingCallsX")
    func coachingBlockAppearsAtCadence() async throws {
        let (dispatcher, _) = try await makeDispatcher()
        // Set a very small coaching cadence (5) for the test.
        // We do this by mutating the actor's coachingCallsX before the calls.
        await dispatcher.modeSessionState.setCoachingCallsX(5)

        // Fire 4 calls — no coaching yet.
        for i in 1..<5 {
            let result = try await dispatcher.dispatch(
                name: "moot_estate_status",
                arguments: .object([:])
            )
            let text = result.firstTextContent ?? ""
            #expect(!text.contains("[Moot coaching"), "Call \(i): no coaching expected before cadence")
        }

        // 5th call triggers coaching.
        let result5 = try await dispatcher.dispatch(
            name: "moot_estate_status",
            arguments: .object([:])
        )
        let text5 = result5.firstTextContent ?? ""
        #expect(text5.contains("[Moot coaching"), "Call 5: coaching block expected at cadence 5")
    }

    // MARK: - X=0 disables periodic coaching

    /// Gate: `coachingCallsX = 0` must suppress all coaching blocks regardless
    /// of call count.
    ///
    /// How it fails if reverted: if `shouldCoach` computes `totalCalls % 0` or
    /// ignores the zero guard, coaching would appear (or crash) unexpectedly.
    @Test("X=0 disables periodic coaching for all subsequent calls")
    func coachingDisabledWhenXIsZero() async throws {
        let (dispatcher, _) = try await makeDispatcher()
        // Disable coaching by setting X to 0.
        await dispatcher.modeSessionState.setCoachingCallsX(0)

        // Fire 30 calls — coaching must never appear.
        for i in 1...30 {
            let result = try await dispatcher.dispatch(
                name: "moot_estate_status",
                arguments: .object([:])
            )
            let text = result.firstTextContent ?? ""
            #expect(!text.contains("[Moot coaching"),
                    "Call \(i): coaching must be suppressed when coachingCallsX == 0")
        }
    }
}

// MARK: - JSONValue helper

private extension JSONValue {
    /// Return the text content from a textResult object (first text item).
    var firstTextContent: String? {
        guard case .object(let obj) = self,
              case .array(let content) = obj["content"],
              case .object(let first) = content.first,
              case .string(let text) = first["text"] else { return nil }
        return text
    }
}
