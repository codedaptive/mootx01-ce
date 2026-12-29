import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

/// Tests that `moot_federated_recall` correctly rejects non-string values for
/// `hydration_level` with `invalidParams`, and validates the `limit` clamp guard.
///
/// The dispatcher is built in single-estate mode; `requester_estate_id` is the
/// handle's own UUID. With no other estate to search the call reaches
/// the `hydration_level` decode (`AriaV2FederatedSearchRequest`) before any
/// federation work takes place.
///
/// ## What these tests prove
///
///   A. Number as hydration_level → invalidParams (a non-string JSON value
///      must not silently fall through to the `.structured` default).
///
///   B. Valid string values unchanged — "structured", "full", "bitmapOnly" all
///      succeed (or return the no-grant isError:true), not invalidParams.
///
///   C. Unknown string value → invalidParams (existing behaviour, regression guard).
///
///   D. Absent hydration_level (key not present) → no invalidParams thrown (the decoder
///      reads it with optionalString, so an absent key stays nil).
@Suite("HydrationDecode dispatch", .serialized)
struct HydrationDecodeTests {

    // MARK: - Helpers

    /// Build a ToolDispatcher and return both it and the requester estate UUID
    /// (needed as the `requester_estate_id` argument to `moot_federated_recall`).
    private func makeDispatcher() async throws -> (ToolDispatcher, UUID) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "hydration-decode-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        return (dispatcher, handle.estateUUID)
    }

    // MARK: - A. Non-string number → invalidParams

    /// A JSON integer sent as hydration_level must throw invalidParams.
    /// Without this check the call would silently return .structured (the
    /// default), accepting semantically invalid input without error.
    @Test func numberHydrationLevelThrowsInvalidParams() async throws {
        let (dispatcher, requesterID) = try await makeDispatcher()
        do {
            _ = try await dispatcher.dispatch(
                name: "moot_federated_recall",
                arguments: .object([
                    "requester_estate_id": .string(requesterID.uuidString),
                    "hydration_level": .integer(1),
                ])
            )
            Issue.record("Integer hydration_level must throw invalidParams, but did not throw")
        } catch let error as JSONRPCError {
            #expect(
                error.code == JSONRPCErrorCode.invalidParams,
                "Integer hydration_level must throw invalidParams; got code \(error.code)"
            )
            #expect(
                error.message.contains("hydration_level"),
                "invalidParams error must name the offending argument; got: \(error.message)"
            )
        }
    }

    // MARK: - B. Valid string values do not throw invalidParams

    /// "structured" must not throw invalidParams (call may return isError:true due
    /// to no-grant refusal, but must not throw an out-of-band invalidParams error).
    @Test func structuredHydrationLevelDoesNotThrow() async throws {
        let (dispatcher, requesterID) = try await makeDispatcher()
        // No throw expected — if no-grant refusal happens that is a tool-level
        // isError:true result, not a JSONRPCError. The call must return a JSON object.
        let result = try await dispatcher.dispatch(
            name: "moot_federated_recall",
            arguments: .object([
                "requester_estate_id": .string(requesterID.uuidString),
                "hydration_level": .string("structured"),
            ])
        )
        #expect(result.objectValue != nil, "Expected a JSON object response for structured hydration")
    }

    /// "full" must not throw invalidParams.
    @Test func fullHydrationLevelDoesNotThrow() async throws {
        let (dispatcher, requesterID) = try await makeDispatcher()
        let result = try await dispatcher.dispatch(
            name: "moot_federated_recall",
            arguments: .object([
                "requester_estate_id": .string(requesterID.uuidString),
                "hydration_level": .string("full"),
            ])
        )
        #expect(result.objectValue != nil, "Expected a JSON object response for full hydration")
    }

    /// "bitmapOnly" must not throw invalidParams.
    @Test func bitmapOnlyHydrationLevelDoesNotThrow() async throws {
        let (dispatcher, requesterID) = try await makeDispatcher()
        let result = try await dispatcher.dispatch(
            name: "moot_federated_recall",
            arguments: .object([
                "requester_estate_id": .string(requesterID.uuidString),
                "hydration_level": .string("bitmapOnly"),
            ])
        )
        #expect(result.objectValue != nil, "Expected a JSON object response for bitmapOnly hydration")
    }

    // MARK: - C. Unknown string value → invalidParams (regression guard)

    /// An unknown hydration_level string must throw invalidParams.
    ///
    /// The message must name the offending value
    /// (`unsupportedHydration("ultraHydrated")`). The `.disabled` message below
    /// states why this case is not running.
    @Test(.disabled("Waits on conversion to the v2 result envelope: this case expects a thrown JSONRPCError for an unknown hydration_level, and v2 answers a bad argument value through the tool result envelope, as testShapedRecallUnknownPresetFailsClosed asserts. Do not delete; do not weaken to pass."))
    func unknownHydrationLevelStringThrowsInvalidParams() async throws {
        let (dispatcher, requesterID) = try await makeDispatcher()
        do {
            _ = try await dispatcher.dispatch(
                name: "moot_federated_recall",
                arguments: .object([
                    "requester_estate_id": .string(requesterID.uuidString),
                    "hydration_level": .string("ultraHydrated"),
                ])
            )
            Issue.record("Unknown hydration_level string must throw invalidParams, but did not throw")
        } catch let error as JSONRPCError {
            #expect(
                error.code == JSONRPCErrorCode.invalidParams,
                "Unknown hydration_level string must throw invalidParams; got code \(error.code)")
            #expect(
                error.message.contains("ultraHydrated"),
                "invalidParams error must name the offending value; got: \(error.message)")
        }
    }

    // MARK: - D. Absent hydration_level does not throw

    /// Omitting hydration_level entirely must not throw: `AriaV2FederatedSearchRequest`
    /// reads it with optionalString, so an absent key stays nil. Callers that never supply the field must be unaffected.
    @Test func absentHydrationLevelDoesNotThrow() async throws {
        let (dispatcher, requesterID) = try await makeDispatcher()
        let result = try await dispatcher.dispatch(
            name: "moot_federated_recall",
            arguments: .object([
                "requester_estate_id": .string(requesterID.uuidString),
            ])
        )
        #expect(result.objectValue != nil, "Expected a JSON object response when hydration_level absent")
    }

    // MARK: - E. clampLimit guards on moot_federated_recall

    /// A negative `limit` on `moot_federated_recall` must throw `invalidParams`.
    /// The limit goes through clampLimit and must not reach the substrate raw.
    @Test func federatedSearchNegativeLimitThrowsInvalidParams() async throws {
        let (dispatcher, requesterID) = try await makeDispatcher()
        do {
            _ = try await dispatcher.dispatch(
                name: "moot_federated_recall",
                arguments: .object([
                    "requester_estate_id": .string(requesterID.uuidString),
                    "limit": .integer(-1),
                ])
            )
            Issue.record("Negative limit must throw invalidParams, but did not throw")
        } catch let error as JSONRPCError {
            #expect(
                error.code == JSONRPCErrorCode.invalidParams,
                "Negative limit must throw invalidParams; got code \(error.code)"
            )
            #expect(
                error.message.contains("limit"),
                "invalidParams error must name the offending argument; got: \(error.message)"
            )
        }
    }

    /// An over-ceiling `limit` on `moot_federated_recall` must be silently clamped.
    @Test func federatedSearchOverCeilingLimitDoesNotThrow() async throws {
        let (dispatcher, requesterID) = try await makeDispatcher()
        // Should not throw — clamped to 500 before reaching the substrate.
        let result = try await dispatcher.dispatch(
            name: "moot_federated_recall",
            arguments: .object([
                "requester_estate_id": .string(requesterID.uuidString),
                "limit": .integer(1_000_000),
            ])
        )
        #expect(result.objectValue != nil, "Expected a JSON object response for over-ceiling limit (clamped)")
    }
}
