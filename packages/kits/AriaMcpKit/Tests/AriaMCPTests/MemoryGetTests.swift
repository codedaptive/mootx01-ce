// MemoryGetTests.swift: the moot_memory_get suite and its found cases (axis 1).
// Not-found and the containment gate: MemoryGetTests+ContainmentGate.swift and
// MemoryGetTests+NearAnchorPivot.swift; tunnel disclosure: MemoryGetTests+TunnelDisclosure.swift;
// withdrawn rows, search parity and estateID routing: MemoryGetTests+WithdrawnAndRouting.swift;
// the harness: MemoryGetTests+Support.swift.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

/// `moot_memory_get` — fetch one memory drawer by id, in full.
///
/// Reifies the ARIA `recall` verb constrained by an exact identifier.
///
/// Four axes under test:
///   1. Found — full content verbatim, matches captured text exactly.
///   2. Not-found — a genuinely absent id gets the tool-family's standard
///      structured error (JSONRPCError.invalidParams, "Memory not found: …").
///   3. Containment gate — a drawer that EXISTS but fails the same default
///      gate moot_memory_search applies (restricted/secret sensitivity,
///      untrustworthy trust, non-currentlyBelieve state, or tombstoned) is
///      reported not-found, identical to a genuinely absent id — the by-id
///      door must never become a way to confirm such content exists.
///   4. estateID routing — omitted routes to the default estate; the
///      default estate's own UUID is accepted; a non-default estate UUID is
///      refused (the same gate `moot_memory_search` honors).
///
/// `.serialized`: every case opens live in-memory estates and touches
/// content directly via `kit.capture`, matching the discipline in
/// `MultiEstateRoutingTests`/`VaultToolsTests`.
@Suite("moot_memory_get", .serialized)
struct MemoryGetTests {

    // MARK: - 1. Found: full content verbatim

    @Test func foundReturnsFullContentVerbatim() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "mg-found")
        let handle = try await openEstate(in: kit, owner: owner)
        let verbatim = "The exact captured text, byte for byte — not a 120-char preview."
        let drawer = try await seed(verbatim, in: handle, kit: kit)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let result = try await dispatcher.dispatch(
            name: "moot_memory_get", arguments: getArgs(id: drawer.id))

        #expect(!isError(result), "a found drawer must not be an error result")
        let compact = try #require(text(of: result))
        // v2 compact text confirms the fetch succeeded.
        #expect(compact.contains("Fetched"), "compact text must confirm the fetch; got: \(compact)")
        // v2 structured data carries the full verbatim content; check via string representation.
        let resultStr = "\(result)"
        // memory_id is stored as lowercase in v2; compare case-insensitively.
        #expect(resultStr.lowercased().contains(drawer.id.lowercased()),
            "response must reference the memory id; got: \(compact)")
        #expect(resultStr.contains("content"),
            "response must carry a content field; got: \(compact)")
        // The verbatim block appears whole and untruncated in the content field.
        #expect(resultStr.contains(verbatim),
            "response must contain the exact captured text verbatim; got: \(compact)")
    }

    /// v2 moot_memory_get depth:full carries full metadata in
    /// structuredContent.data.memories[0]. Asserts each field as a key-and-value
    /// pair from the decoded structure, not a substring of the stringified result —
    /// substring checks can pass on argument echoes and unrelated keys.
    @Test func foundIncludesMetadata() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "mg-metadata")
        let handle = try await openEstate(in: kit, owner: owner)
        let source = try await seed("source memory", room: "mg-tests", in: handle, kit: kit)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let result = try await dispatcher.dispatch(
            name: "moot_memory_get", arguments: getArgs(id: source.id))
        #expect(!isError(result), "found drawer must not be an error result; got: \(result)")

        // Read key-and-value pairs from structuredContent.data.memories[0].
        // `AriaV2MemoryOperations.get(_:)` renders this object; the depth:full tunnels
        // come from `AriaV2GeniusLocusMemoryBackend.get`.
        let sc = result.objectValue?["structuredContent"]?.objectValue
        let firstMemory = sc?["data"]?.objectValue?["memories"]?.arrayValue?.first?.objectValue

        // Placement: wing and room from placement subobject.
        let placement = firstMemory?["placement"]?.objectValue
        #expect(placement?["room"]?.stringValue == "mg-tests",
            "room must be 'mg-tests' in placement.room; got: \(String(describing: placement))")

        // Temporal fields: present and non-empty ISO8601 strings.
        let filedAt = firstMemory?["filed_at"]?.stringValue
        #expect(filedAt?.isEmpty == false,
            "filed_at must be a non-empty date string; got: \(String(describing: filedAt))")
        let eventTime = firstMemory?["event_time"]?.stringValue
        #expect(eventTime?.isEmpty == false,
            "event_time must be a non-empty date string; got: \(String(describing: eventTime))")

        // Adjective-axis fields: each must be present and non-empty.
        let state = firstMemory?["state"]?.stringValue
        #expect(state?.isEmpty == false, "state must be present; got: \(String(describing: state))")
        let trust = firstMemory?["trust"]?.stringValue
        #expect(trust?.isEmpty == false, "trust must be present; got: \(String(describing: trust))")
        // sensitivity reflects the .normal tier passed to seed().
        let sensitivity = firstMemory?["sensitivity"]?.stringValue
        #expect(sensitivity == "normal",
            "sensitivity must reflect seed's .normal tier; got: \(String(describing: sensitivity))")
        let exportability = firstMemory?["exportability"]?.stringValue
        #expect(exportability?.isEmpty == false,
            "exportability must be present; got: \(String(describing: exportability))")
        let confirmation = firstMemory?["confirmation"]?.stringValue
        #expect(confirmation?.isEmpty == false,
            "confirmation must be present; got: \(String(describing: confirmation))")
        // lineage_id must be a non-empty UUID string.
        let lineageID = firstMemory?["lineage_id"]?.stringValue
        #expect(lineageID?.isEmpty == false,
            "lineage_id must be present; got: \(String(describing: lineageID))")
    }

    /// v2 moot_memory_get depth:full carries the memory's active linked tunnels
    /// in structuredContent.data.memories[0].tunnels. Each tunnel row carries
    /// tunnel_id, kind, lifecycle, and far_endpoint_id when the far end is a
    /// specific drawer (not a room-level endpoint).
    @Test func foundIncludesLinkedTunnelSummary() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "mg-metadata")
        let handle = try await openEstate(in: kit, owner: owner)
        let source = try await seed("source memory", room: "mg-tests", in: handle, kit: kit)
        let target = try await seed("target memory", room: "mg-tests", in: handle, kit: kit)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        // Link the two so the by-id fetch on `source` has a tunnel to summarize.
        let link = try await dispatcher.dispatch(
            name: "moot_link_memories",
            arguments: .object([
                "from_id": .string(source.id),
                "to_id": .string(target.id),
                "relationship": .string("relates"),
            ])
        )
        #expect(!isError(link))

        let result = try await dispatcher.dispatch(
            name: "moot_memory_get", arguments: getArgs(id: source.id))
        #expect(!isError(result), "memory_get on a found drawer must not be an error result")

        // depth:full response carries structured tunnel rows in
        // structuredContent.data.memories[0].tunnels.
        let sc = result.objectValue?["structuredContent"]?.objectValue
        let firstMemory = sc?["data"]?.objectValue?["memories"]?.arrayValue?.first?.objectValue
        let tunnels = firstMemory?["tunnels"]?.arrayValue
        #expect(tunnels?.count == 1,
            "depth:full must carry the single active linked tunnel; got: \(String(describing: tunnels))")
        // The far_endpoint_id must reference the target's drawer id (lowercase canonical).
        let farID = tunnels?.first?.objectValue?["far_endpoint_id"]?.stringValue
        #expect(farID?.lowercased() == target.id.lowercased(),
            "far_endpoint_id must reference the linked target drawer; got: \(String(describing: farID))")
    }
}
