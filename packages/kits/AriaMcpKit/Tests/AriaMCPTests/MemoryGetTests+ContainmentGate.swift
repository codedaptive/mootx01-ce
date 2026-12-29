// MemoryGetTests+ContainmentGate.swift: a genuinely absent id, and rows gated by
// adjective or provenance sensitivity, get the same not-found refusal.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension MemoryGetTests {

    // MARK: - 2. Not-found: genuinely absent id

    @Test func notFoundThrowsStandardStructuredError() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "mg-absent")
        let handle = try await openEstate(in: kit, owner: owner)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let fakeID = UUID().uuidString
        // v2 returns a refusal (isError:true) for not-found, rather than throwing.
        let result = try await dispatcher.dispatch(
            name: "moot_memory_get", arguments: getArgs(id: fakeID))
        #expect(isError(result),
            "a genuinely absent id must produce an error result, not a fabricated row")
        let msg = text(of: result) ?? ""
        // The refusal is the generic `memory_not_found` message from `get(_:)`;
        // the specific id is not embedded in the compact text.
        #expect(msg == "No authorized memory matched the requested reference.",
            "not-found compact text must be the exact generic message; got: \(msg)")
    }

    // MARK: - 3. Containment gate: exists but must never leak through the by-id door

    @Test func restrictedSensitivityDrawerIsReportedNotFound() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "mg-restricted")
        let handle = try await openEstate(in: kit, owner: owner)
        let secret = try await seed(
            "a restricted secret that must never leak through the by-id door",
            sensitivity: .restricted, in: handle, kit: kit)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        // v2 returns a refusal (isError:true) for gated drawers, not a throw.
        let result = try await dispatcher.dispatch(
            name: "moot_memory_get", arguments: getArgs(id: secret.id))
        #expect(isError(result),
            "a restricted-sensitivity drawer must not be returned by the by-id door; got: \(result)")

        // Identical shape to a genuinely absent id — the caller cannot distinguish
        // "exists but gated" from "never existed." The backend `get` filters gated rows
        // out with `.sensitivityAtMost`, so both paths leave no authorized record and
        // `get(_:)` returns the same `memory_not_found` refusal.
        let absentResult = try await dispatcher.dispatch(
            name: "moot_memory_get", arguments: getArgs(id: UUID().uuidString))
        #expect(isError(absentResult),
            "a genuinely absent id must also produce an error result")
        let gatedText = text(of: result)
        let absentText = text(of: absentResult)
        #expect(gatedText == absentText,
            "restricted-sensitivity refusal must be byte-identical to the absent-id refusal — caller cannot probe for existence. gated: \(gatedText ?? "nil"), absent: \(absentText ?? "nil")")
    }

    @Test func secretSensitivityDrawerIsReportedNotFound() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "mg-secret")
        let handle = try await openEstate(in: kit, owner: owner)
        let secret = try await seed(
            "top secret content", sensitivity: .secret, in: handle, kit: kit)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        // v2 returns a refusal (isError:true) for gated drawers; the adjective-
        // sensitivity gate filters these before the not-found path is reached.
        let result = try await dispatcher.dispatch(
            name: "moot_memory_get", arguments: getArgs(id: secret.id))
        #expect(isError(result),
            "secret-sensitivity drawer must not be returned by the by-id door; got: \(result)")
    }

    // Provenance gate: the two cases above exercise the ADJECTIVE sensitivity
    // axis, which the RecallFrame chain gates; the PROVENANCE axis (bits 30-35)
    // is checked separately below. moot_memory_search redacts provenance
    // Restricted/Secret previews while still surfacing the row id, so by-id must
    // not become a second door to the body the redaction withheld.

    @Test func provenanceRestrictedDrawerIsReportedNotFound() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "mg-prov-restricted")
        let handle = try await openEstate(in: kit, owner: owner)
        let body = "provenance-restricted body must not leak through memory-get"
        let drawer = try await seedProvenance(
            body, provenanceSensitivity: .restricted, in: handle, kit: kit)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        // v2 returns refusal for provenance-gated drawers.
        let result = try await dispatcher.dispatch(
            name: "moot_memory_get", arguments: getArgs(id: drawer.id))
        #expect(isError(result),
            "provenance-restricted drawer must be reported not-found; got: \(result)")
        #expect(!"\(result)".contains(body),
            "the not-found shape must not leak the withheld content")
    }

    @Test func provenanceSecretDrawerIsReportedNotFound() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "mg-prov-secret")
        let handle = try await openEstate(in: kit, owner: owner)
        let body = "provenance-secret body must not leak through memory-get"
        let drawer = try await seedProvenance(
            body, provenanceSensitivity: .secret, in: handle, kit: kit)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let result = try await dispatcher.dispatch(
            name: "moot_memory_get", arguments: getArgs(id: drawer.id))
        #expect(isError(result),
            "provenance-secret drawer must be reported not-found; got: \(result)")
        #expect(!"\(result)".contains(body),
            "the not-found shape must not leak the withheld content")
    }

    /// The other half of the provenance gate: it must be a gate, not a wall.
    /// Provenance `.normal` and `.elevated` are BELOW the redaction boundary and
    /// must still return verbatim content, or the gate would close the by-id
    /// door on ordinary rows.
    @Test func provenanceNormalAndElevatedDrawersAreReturnedInFull() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "mg-prov-open")
        let handle = try await openEstate(in: kit, owner: owner)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        for tier: LocusKit.Sensitivity in [.normal, .elevated] {
            let body = "provenance-\(tier) body must be returned verbatim by memory-get"
            let drawer = try await seedProvenance(
                body, provenanceSensitivity: tier, in: handle, kit: kit)

            let result = try await dispatcher.dispatch(
                name: "moot_memory_get", arguments: getArgs(id: drawer.id))
            // v2 structured data includes content field; check via string representation.
            #expect("\(result)".contains(body),
                "provenance \(tier) is below the redaction boundary and must return full content")
        }
    }

    /// Indistinguishability, the property the gate exists to protect: a gated
    /// row and an absent id must produce the SAME message text, so by-id lookup
    /// cannot be used as an existence oracle for redacted content.
    @Test func provenanceGatedMessageIsByteIdenticalToAbsentIDMessage() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "mg-prov-oracle")
        let handle = try await openEstate(in: kit, owner: owner)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // In v2 moot_memory_get returns a refusal (isError:true, not throw) for
        // not-found and gated drawers. Extract the compact text to compare shapes.
        func message(forID id: String) async -> String? {
            do {
                let r = try await dispatcher.dispatch(
                    name: "moot_memory_get", arguments: getArgs(id: id))
                // If the result is an error refusal, return its compact text.
                if isError(r) {
                    return text(of: r)
                }
                return nil
            } catch let error as JSONRPCError {
                return error.message
            } catch {
                return nil
            }
        }

        for tier: LocusKit.Sensitivity in [.restricted, .secret] {
            let drawer = try await seedProvenance(
                "gated body for \(tier)", provenanceSensitivity: tier, in: handle, kit: kit)

            guard let gated = await message(forID: drawer.id) else {
                Issue.record("provenance \(tier) drawer must be reported not-found")
                continue
            }
            // Compare against the absent-id message for the SAME id, so the
            // only possible difference would be the shape, not the id text.
            let absentID = UUID().uuidString
            guard let absent = await message(forID: absentID) else {
                Issue.record("absent id must be reported not-found")
                continue
            }
            // In v2 both return the same generic refusal message — byte-identical.
            // (v2 does not embed the specific id in the compact text, so no
            //  replacingOccurrences substitution is needed.)
            #expect(gated == absent,
                "provenance \(tier) message must be byte-identical to the absent-id message")
        }
    }
}
