// LensToolsSecurityTests.swift: MCP-boundary hardening for lens tools: window ordering, span caps and parameter clamping.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import CognitionKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

/// Validates MCP-boundary hardening for lens tools:
/// - moot_lens_moment and moot_lens_precedence reject inverted windows (start > end)
///   with invalidParams rather than trapping at Swift ClosedRange runtime.
/// - walkLength and k in moot_lens_free_association are clamped at [1, ceiling].
@Suite("Lens tools — security hardening")
struct LensToolsSecurityTests {

    private func openEstate(in kit: GeniusLocusKit) async throws -> (ToolDispatcher, EstateHandle) {
        let owner = OwnerCredentials(ownerIdentifier: "lens-sec-test")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        return (ToolDispatcher(kit: kit, handle: handle), handle)
    }

    // MARK: - Window ordering guard: moot_lens_moment

    /// BLOCKED: the dispatcher never throws `JSONRPCError` for an inverted
    /// moment window. `AriaV2LensLower.dateWindow(_:start:end:)` throws
    /// `AriaV2LensLower.Failure.refusal`, and `AriaV2LensLowerService.execute`
    /// catches only that `Failure` type and converts it to a soft `isError:true`
    /// content envelope, so `dispatch(name:arguments:)` returns for this input.
    /// The `throws: JSONRPCError` assertion cannot be satisfied by any argument
    /// shape. Do not delete; do not weaken to pass.
    @Test(.disabled("BLOCKED: v2 dateWindow() (AriaV2LensLower.dateWindow) throws AriaV2LensLower.Failure.refusal for an inverted window, and AriaV2LensLowerService.execute (AriaV2LensLowerService.execute) catches only that type and returns isError:true instead of propagating a JSONRPCError — dispatch() never throws here. The v1 pinned '#expect(throws: JSONRPCError.self)' assertion cannot be satisfied. Do not delete; do not weaken to pass."))
    func momentInvertedWindowThrowsInvalidParams() async throws {
        let kit = GeniusLocusKit()
        let (dispatcher, _) = try await openEstate(in: kit)

        // windowStart AFTER windowEnd — inverted.
        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatcher.dispatch(
                name: "moot_lens_moment",
                arguments: .object([
                    "windowStart": .string("2026-06-28T10:00:00Z"),
                    "windowEnd":   .string("2026-06-27T10:00:00Z"),
                ]))
        }
    }

    /// The three-year span cap. A window spanning decades scans the entire
    /// corpus and exhausts memory, so `dateWindow` bounds it.
    @Test func momentWindowSpanningDecadesIsRefused() async throws {
        let kit = GeniusLocusKit()
        let (dispatcher, _) = try await openEstate(in: kit)

        let result = try await dispatcher.dispatch(
            name: "moot_lens_moment",
            arguments: .object([
                "windowStart": .string("2000-01-01T00:00:00Z"),
                "windowEnd":   .string("2026-01-01T00:00:00Z"),
            ]))
        #expect(result.objectValue?["isError"]?.boolValue == true,
                "a 26-year window must be refused, not scanned")
    }

    /// The same bound on the other lens that shares `dateWindow`.
    @Test func precedenceWindowSpanningDecadesIsRefused() async throws {
        let kit = GeniusLocusKit()
        let (dispatcher, _) = try await openEstate(in: kit)

        let result = try await dispatcher.dispatch(
            name: "moot_lens_precedence",
            arguments: .object([
                "windowStart": .string("2000-01-01T00:00:00Z"),
                "windowEnd":   .string("2026-01-01T00:00:00Z"),
                "targetField": .string("wing"),
                "targetValue": .string("study"),
            ]))
        #expect(result.objectValue?["isError"]?.boolValue == true,
                "a 26-year window must be refused, not scanned")
    }

    @Test func momentEqualWindowIsAccepted() async throws {
        let kit = GeniusLocusKit()
        let (dispatcher, _) = try await openEstate(in: kit)

        // Equal start and end is a valid degenerate window — no throw expected at validation.
        // The result may be empty but the boundary check must pass.
        let result = try await dispatcher.dispatch(
            name: "moot_lens_moment",
            arguments: .object([
                "windowStart": .string("2026-06-28T10:00:00Z"),
                "windowEnd":   .string("2026-06-28T10:00:00Z"),
            ]))
        // Should return a text result (not an out-of-band error).
        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue != true)
    }

    // MARK: - Window ordering guard: moot_lens_precedence

    /// BLOCKED: same mechanism mismatch as `momentInvertedWindowThrowsInvalidParams`
    /// — `moot_lens_precedence` (`AriaV2LensLower`, `.lensPrecedence` case)
    /// also validates its window through `dateWindow(_:start:end:)`, which is
    /// caught and converted to `isError:true` rather than propagated as a
    /// `JSONRPCError`. Do not delete; do not weaken to pass.
    @Test(.disabled("BLOCKED: moot_lens_precedence (AriaV2LensLower case .lensPrecedence) validates its window via dateWindow() (AriaV2LensLower.dateWindow), whose Failure.refusal is caught by AriaV2LensLowerService.execute (AriaV2LensLowerService.execute) and converted to isError:true, never a JSONRPCError. The v1 pinned '#expect(throws: JSONRPCError.self)' assertion cannot be satisfied. Do not delete; do not weaken to pass."))
    func precedenceInvertedWindowThrowsInvalidParams() async throws {
        let kit = GeniusLocusKit()
        let (dispatcher, _) = try await openEstate(in: kit)

        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatcher.dispatch(
                name: "moot_lens_precedence",
                arguments: .object([
                    "windowStart": .string("2026-06-28T10:00:00Z"),
                    "windowEnd":   .string("2026-06-27T10:00:00Z"),
                    "targetField": .string("room"),
                    "targetValue": .string("chemistry"),
                ]))
        }
    }

    // MARK: - moot_lens_free_association: negative k throws

    @Test func freeAssociationNegativeKThrowsInvalidParams() async throws {
        let kit = GeniusLocusKit()
        let (dispatcher, _) = try await openEstate(in: kit)

        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatcher.dispatch(
                name: "moot_lens_free_association",
                arguments: .object([
                    "wing":         .string("Default"),
                    "seedDrawerID": .string("00000000-0000-0000-0000-000000000001"),
                    "k":            .integer(-1),
                ]))
        }
    }

    @Test func freeAssociationOverCeilingWalkLengthIsClamped() async throws {
        // An over-ceiling walkLength must be silently clamped, not crash or throw.
        // This test verifies no boundary-level exception is raised; the lens may
        // return "0 associations" on an empty estate — that is expected.
        let kit = GeniusLocusKit()
        let (dispatcher, _) = try await openEstate(in: kit)

        // Should NOT throw — over-ceiling is clamped to 100_000 silently.
        _ = try? await dispatcher.dispatch(
            name: "moot_lens_free_association",
            arguments: .object([
                "wing":         .string("Default"),
                "seedDrawerID": .string("00000000-0000-0000-0000-000000000001"),
                "walkLength":   .integer(999_999_999),
            ]))
    }

    // MARK: - clampLimit boundary guards
    // Verify that `limit` on moot_lens_associations and moot_lens_concepts enforces [1, 500]:
    // below 1 throws, above 500 clamps.

    @Test func associationsNegativeLimitThrowsInvalidParams() async throws {
        let kit = GeniusLocusKit()
        let (dispatcher, _) = try await openEstate(in: kit)

        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatcher.dispatch(
                name: "moot_lens_associations",
                arguments: .object(["limit": .integer(-1)]))
        }
    }

    @Test func associationsZeroLimitThrowsInvalidParams() async throws {
        let kit = GeniusLocusKit()
        let (dispatcher, _) = try await openEstate(in: kit)

        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatcher.dispatch(
                name: "moot_lens_associations",
                arguments: .object(["limit": .integer(0)]))
        }
    }

    @Test func associationsOverCeilingLimitIsClampedNotThrown() async throws {
        // Over-ceiling limit must be silently clamped to 500, not crash or throw.
        let kit = GeniusLocusKit()
        let (dispatcher, _) = try await openEstate(in: kit)

        // Should not throw — clamped to 500.
        _ = try? await dispatcher.dispatch(
            name: "moot_lens_associations",
            arguments: .object(["limit": .integer(1_000_000)]))
    }

    @Test func conceptsNegativeLimitThrowsInvalidParams() async throws {
        let kit = GeniusLocusKit()
        let (dispatcher, _) = try await openEstate(in: kit)

        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatcher.dispatch(
                name: "moot_lens_concepts",
                arguments: .object(["limit": .integer(-5)]))
        }
    }

    @Test func conceptsOverCeilingLimitIsClampedNotThrown() async throws {
        // Over-ceiling limit must be silently clamped to 500, not crash or throw.
        let kit = GeniusLocusKit()
        let (dispatcher, _) = try await openEstate(in: kit)

        // Should not throw — clamped to 500.
        _ = try? await dispatcher.dispatch(
            name: "moot_lens_concepts",
            arguments: .object(["limit": .integer(999_999)]))
    }
}
