// ProvisionedModesConfigDispatchTests.swift: estate-provisioned modes preferences wired through dispatch.
import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

// MARK: - Provisioned modes config tests

/// Gate tests for estate-provisioned modes preferences.
///
/// These three tests are discriminating gates:
///
///   - provisioned sticky_enabled=false ⇒ declarations accepted-but-not-stored
///       (advisory-only path, same observable shape as absent sticky state).
///
///   - provisioned coaching_calls=0 ⇒ no coaching block ever fired, even at
///       call 25 (the default cadence).
///
///   - provisioned coaching_calls=2 ⇒ coaching block appears on call 2.
///       Discriminating: fails if the provisioned value is ignored and the
///       default cadence (25) is in effect, because call 2 would NOT
///       trigger coaching at cadence 25.
///
/// All three tests use a real in-memory estate to exercise the full wiring:
///   provisionModesConfig → kit.provisionedModesConfig(for:) → applyPreferences
@Suite("provisioned modes config — dispatch wiring", .serialized)
struct ProvisionedModesConfigDispatchTests {

    private func makeProvisionedDispatcher(
        stickyEnabled: Bool,
        coachingCalls: Int,
        owner: String
    ) async throws -> (ToolDispatcher, EstateHandle) {
        let kit = GeniusLocusKit()
        let ownerCreds = OwnerCredentials(ownerIdentifier: owner)
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: ownerCreds, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: ownerCreds,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        // Provision the modes config before constructing the dispatcher so
        // the first dispatch call reads the provisioned value.
        try await kit.provisionModesConfig(
            ModesManifest(stickyEnabled: stickyEnabled, coachingCalls: coachingCalls),
            for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        return (ToolDispatcher(kit: kit, handle: handle), handle)
    }

    // MARK: - sticky_enabled=false ⇒ declarations accepted-but-not-stored

    /// How it fails if reverted: if stickyEnabled=false is not applied from
    /// the provisioned config, stickyEnabled remains true (spec default) and
    /// declarations WOULD be stored, so stickyDeclaration would be non-nil
    /// and the #expect fires.
    @Test("P1: provisioned sticky_enabled=false — mode declaration accepted but not stored")
    func provisionedStickyEnabledFalseDeclarationNotStored() async throws {
        let (dispatcher, _) = try await makeProvisionedDispatcher(
            stickyEnabled: false,
            coachingCalls: 25,
            owner: "prov-modes-p1-test"
        )

        // First call: apply provisioned config + declare a mode.
        var args: [String: JSONValue] = ["mode": .string("Recall=Auto")]
        _ = try await dispatcher.dispatch(
            name: "moot_estate_status",
            arguments: .object(args))

        // Verify provisioned preference was applied.
        let stickyOn = await dispatcher.modeSessionState.stickyEnabled
        #expect(!stickyOn, "applyPreferences must have set stickyEnabled=false from the provisioned config")

        // The declaration was accepted (no invalidParams) but the sticky state
        // must NOT be updated — advisory-only mode, same as absent sticky state.
        let decl = await dispatcher.modeSessionState.stickyDeclaration
        #expect(decl == nil,
                "sticky_enabled=false: mode declaration must be accepted-but-not-stored; got: \(String(describing: decl?.modeName))")

        // Subsequent call without mode — no sticky recall variant should be injected.
        args = ["query": .string("sticky disabled test")]
        let result = try await dispatcher.dispatch(name: "moot_memory_search", arguments: .object(args))
        let isError = result.objectValue?["isError"]?.boolValue ?? false
        #expect(!isError, "moot_memory_search must not error when sticky_enabled=false prevents sticky injection")
    }

    // MARK: - coaching_calls=0 ⇒ no coaching block at any count

    /// How it fails if reverted: if coaching_calls=0 is not applied from the
    /// provisioned config, coachingCallsX remains 25 (spec default) and coaching
    /// fires at call 25, causing the text.contains check to find "[Moot coaching".
    @Test("P2: provisioned coaching_calls=0 — no coaching block ever fired")
    func provisionedCoachingCallsZeroSuppressesCoaching() async throws {
        let (dispatcher, _) = try await makeProvisionedDispatcher(
            stickyEnabled: true,
            coachingCalls: 0,
            owner: "prov-modes-p2-test"
        )

        // Fire 30 calls — coaching must never appear.
        for i in 1...30 {
            let result = try await dispatcher.dispatch(
                name: "moot_estate_status",
                arguments: .object([:]))
            let text = result.firstTextContent ?? ""
            #expect(!text.contains("[Moot coaching"),
                    "Call \(i): coaching must be suppressed when provisioned coaching_calls=0")
        }
    }

    // MARK: - coaching_calls=2 ⇒ coaching block appears on call 2

    /// How it fails if reverted: if coaching_calls=2 is not applied from the
    /// provisioned config, coachingCallsX remains 25 and call 2 does NOT trigger
    /// coaching (25 % 2 ≠ 0 at count 2), so the #expect fires.
    ///
    /// This test is explicitly discriminating: the provisioned value 2 is chosen
    /// because it would not fire under the default cadence of 25.
    @Test("P3: provisioned coaching_calls=2 — coaching block appears on exactly call 2")
    func provisionedCoachingCallsTwoFiresOnCallTwo() async throws {
        let (dispatcher, _) = try await makeProvisionedDispatcher(
            stickyEnabled: true,
            coachingCalls: 2,
            owner: "prov-modes-p3-test"
        )

        // Call 1: no coaching yet (totalCallCount=1, 1 % 2 ≠ 0).
        let result1 = try await dispatcher.dispatch(
            name: "moot_estate_status",
            arguments: .object([:]))
        let text1 = result1.firstTextContent ?? ""
        #expect(!text1.contains("[Moot coaching"),
                "Call 1: no coaching expected (totalCallCount=1 % 2 ≠ 0)")

        // Call 2: coaching must appear (totalCallCount=2, 2 % 2 == 0).
        let result2 = try await dispatcher.dispatch(
            name: "moot_estate_status",
            arguments: .object([:]))
        let text2 = result2.firstTextContent ?? ""
        #expect(text2.contains("[Moot coaching"),
                "Call 2: coaching block expected at cadence 2; got: \(text2.prefix(200))")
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
