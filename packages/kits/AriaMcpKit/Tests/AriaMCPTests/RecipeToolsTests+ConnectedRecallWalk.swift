// RecipeToolsTests+ConnectedRecallWalk.swift: moot_recall_connected walk hydration honours the caller's filter (exportable, user-confirmed, contained).

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import CorpusKit
import SynapseKit
import NeuronKit
import CognitionKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension RecipeToolsTests {

    /// Shared setup for the walk-filter tests: file an anchor (with
    /// optional exportability), file a walk-only target sharing no words with
    /// the query, link target → anchor, and PROVE walk reachability with an
    /// unrestricted control query before any filtered assertion — a gate test
    /// whose walk never reaches the target passes vacuously.
    private func g1WalkFixture(
        kit: GeniusLocusKit, handle: EstateHandle,
        dispatcher: ToolDispatcher,
        anchorContent: String, anchorExportability: String?,
        targetContent: String, targetExportability: String?,
        controlQuery: String
    ) async throws -> (anchor: String, target: String) {
        func fileWith(_ content: String, _ exportability: String?) async throws -> String {
            var fields: [String: JSONValue] = [
                "content": .string(content),
                "subject": .string(String(content.prefix(120))),
                "location": .string("recipe-tests"),
                "wing": .string("recipe-tests"),
            ]
            if let e = exportability { fields["exportability"] = .string(e) }
            let result = try await dispatcher.dispatch(
                name: "moot_file_memory", arguments: .object(fields))
            let text = result.objectValue?["content"]?.arrayValue?.first?
                .objectValue?["text"]?.stringValue ?? ""
            return text.split(separator: "\n").first?
                .split(separator: " ").last.map(String.init) ?? ""
        }

        // Filing order is load-bearing. On the in-memory test estate the
        // scored anchor recall degrades to capture-time-descending order, so
        // the 20-deep anchor pool is simply the 20 NEWEST drawers. The
        // target is filed FIRST (oldest — guaranteed outside the pool, so
        // it can only arrive through the tunnel walk), then 25 distractors
        // to fill the pool, then the anchor LAST (newest — guaranteed in
        // the pool, so the walk always has its seed).
        let target = try await fileWith(targetContent, targetExportability)
        for i in 1...25 {
            _ = try await fileWith(
                "distractor \(i) garden compost rotation and seasonal seed notes", nil)
        }
        let anchor = try await fileWith(anchorContent, anchorExportability)

        // Keep drawers and tunnel in the requested wing: location names the
        // room, not the wing. Direct capture keeps this fixture focused on
        // walk hydration.
        let tunnelFrame = TunnelCaptureFrame(
            sourceWing: "recipe-tests", sourceRoom: "recipe-tests",
            targetWing: "recipe-tests", targetRoom: "recipe-tests",
            label: "g1 walk gate test link", addedBy: "aria-mcp-tests",
            sourceDrawerId: anchor, targetDrawerId: target, kind: .references)
        _ = try await kit.captureTunnel(handle, tunnelFrame, now: Self.fixtureCaptureInstant)

        // CONTROL: unrestricted filter must reach the target through the walk.
        // If this fails the fixture is broken, not the gate.
        let control = try await dispatcher.dispatch(
            name: "moot_recall_connected",
            arguments: .object([
                "query": .string(controlQuery),
                "wing": .string("recipe-tests"),
                "filter": .string("unconfirmed"),
                "limit": .integer(10),
            ]))
        let controlIDs = resultIDs(control)
        #expect(controlIDs.contains(target),
                "FIXTURE: the walk must reach the linked target under an unrestricted filter; got IDs: \(controlIDs)")
        return (anchor, target)
    }

    /// Gate invariant: the CALLER's filter applies to walk
    /// hydration, not only to anchor recall. A non-exportable (born-private)
    /// drawer linked to an exportable anchor must NOT surface its ID
    /// under filter:"exportable", while the exportable anchor itself must.
    @Test func testConnectedRecallWalkHonorsExportableFilter() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "g1-exp"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let fixture = try await g1WalkFixture(
            kit: kit, handle: handle,
            dispatcher: dispatcher,
            anchorContent: "Roadmap review moved to Friday afternoon confirmed",
            anchorExportability: "public",
            targetContent: "VelvetOctopus internal pricing draft numbers",
            targetExportability: nil,
            controlQuery: "roadmap review Friday")

        let result = try await dispatcher.dispatch(
            name: "moot_recall_connected",
            arguments: .object([
                "query": .string("roadmap review Friday"),
                "wing": .string("recipe-tests"),
                "filter": .string("exportable"),
                "limit": .integer(10),
            ]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)
        let ids = resultIDs(result)
        #expect(ids.contains(fixture.anchor),
                "exportable anchor ID must be present; got IDs: \(ids)")
        #expect(!ids.contains(fixture.target),
                "non-exportable row ID must be absent under filter:exportable; got IDs: \(ids)")
    }

    /// Gate invariant, confirmation axis: an unconfirmed drawer
    /// linked to a user-confirmed anchor must NOT surface its ID under
    /// filter:"userConfirmed".
    @Test func testConnectedRecallWalkHonorsUserConfirmedFilter() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "g1-conf"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let fixture = try await g1WalkFixture(
            kit: kit, handle: handle,
            dispatcher: dispatcher,
            anchorContent: "Sprint retro moved to Tuesday morning confirmed",
            anchorExportability: nil,
            targetContent: "CrimsonNarwhal draft merger term sheet notes",
            targetExportability: nil,
            controlQuery: "sprint retro Tuesday")
        _ = try await dispatcher.dispatch(
            name: "moot_confirm_memory",
            arguments: .object(["memory_id": .string(fixture.anchor)]))

        let result = try await dispatcher.dispatch(
            name: "moot_recall_connected",
            arguments: .object([
                "query": .string("sprint retro Tuesday"),
                "wing": .string("recipe-tests"),
                "filter": .string("userConfirmed"),
                "limit": .integer(10),
            ]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)
        let ids = resultIDs(result)
        #expect(ids.contains(fixture.anchor),
                "confirmed anchor ID must be present; got IDs: \(ids)")
        #expect(!ids.contains(fixture.target),
                "unconfirmed row ID must be absent under filter:userConfirmed; got IDs: \(ids)")
    }

    /// Gate invariant, containment axis: a PUBLIC drawer linked to
    /// a contained (born-private) anchor must NOT surface its ID under
    /// filter:"contained" — the inverse of the exportable test.
    @Test func testConnectedRecallWalkHonorsContainedFilter() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "g1-cont"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let fixture = try await g1WalkFixture(
            kit: kit, handle: handle,
            dispatcher: dispatcher,
            anchorContent: "Standup notes archived for Thursday review",
            anchorExportability: nil,
            targetContent: "AmberFalcon public changelog draft for the release",
            targetExportability: "public",
            controlQuery: "standup notes Thursday")

        let result = try await dispatcher.dispatch(
            name: "moot_recall_connected",
            arguments: .object([
                "query": .string("standup notes Thursday"),
                "wing": .string("recipe-tests"),
                "filter": .string("contained"),
                "limit": .integer(10),
            ]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)
        let ids = resultIDs(result)
        #expect(ids.contains(fixture.anchor),
                "contained anchor ID must be present; got IDs: \(ids)")
        #expect(!ids.contains(fixture.target),
                "public row ID must be absent under filter:contained; got IDs: \(ids)")
    }
}
