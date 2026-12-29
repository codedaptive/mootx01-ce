// RecipeToolsTests+ConnectedRecall.swift: moot_recall_connected dispatch: the bridge-linked answer, tombstoned and sensitivity-restricted rows.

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
@testable import AriaMCP

extension RecipeToolsTests {

    // MARK: - recall_connected dispatch

    /// The bridge scenario recall_connected exists for: the answer memory
    /// shares NO words with the query and is reachable only through a
    /// connection edge. File hop-1 (matches the query), file the answer,
    /// link them (a validated tunnel via moot_link_memories), then ask.
    /// Plain similarity cannot surface the answer; the walk must.
    @Test func testConnectedRecallReachesBridgeLinkedAnswer() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "rc"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        func fileOne(_ content: String) async throws -> String {
            var fields = try #require(fileArgs(content: content).objectValue)
            fields["wing"] = .string("recipe-tests")
            let result = try await dispatcher.dispatch(
                name: "moot_file_memory", arguments: .object(fields))
            let text = result.objectValue?["content"]?.arrayValue?.first?
                .objectValue?["text"]?.stringValue ?? ""
            // "filed memory <UUID>" — first line, third token.
            return text.split(separator: "\n").first?
                .split(separator: " ").last.map(String.init) ?? ""
        }

        let hop1 = try await fileOne("Melanie mentioned her sister visited from Cambridge")
        let answer = try await fileOne("Caroline finished the astrophysics degree this spring")
        // Distractors so the anchor pool is not trivially the whole estate.
        _ = try await fileOne("grocery shopping list for the weekend")
        _ = try await fileOne("bicycle maintenance notes and tire pressure")

        // Validated tunnel between hop-1 and the answer (the human-approved
        // edge class; associations are the dream's pending equivalent).
        // `relationship` names the tunnel kind (there is no `label` arg).
        _ = try await dispatcher.dispatch(
            name: "moot_link_memories",
            arguments: .object([
                "from_id": .string(hop1),
                "to_id": .string(answer),
                "relationship": .string("relates"),
            ]))

        let result = try await dispatcher.dispatch(
            name: "moot_recall_connected",
            arguments: .object([
                "query": .string("Melanie sister Cambridge"),
                "wing": .string("recipe-tests"),
                "filter": .string("unconfirmed"),
                "limit": .integer(10),
            ]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)
        // v2 compactText: "Returned N connected recall result(s)."
        let text = try #require(
            obj["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
        #expect(text.contains("connected recall result"),
                "compactText must confirm connected recall results; got: \(text)")
        // The answer drawer ID must appear in structuredContent.data.results.
        let ids = resultIDs(result)
        #expect(ids.contains(answer),
                "the tunnel-linked answer must be reachable via the walk; got IDs: \(ids)")
    }

    /// Gate invariant: a tombstoned (withdrawn) memory linked by a tunnel to
    /// a live anchor must NOT appear in connected-recall results. The walk
    /// discovers the edge and attempts hydration; the gated overload
    /// (insertDefaults plus the caller's filter) excludes the withdrawn row
    /// via .currentlyBelieve.
    @Test func testConnectedRecallExcludesTombstonedRows() async throws {
        let owner = OwnerCredentials(ownerIdentifier: "crg-tomb")
        let kit = GeniusLocusKit()
        let handle = try await openEstate(in: kit, owner: owner)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        func fileOne(_ content: String) async throws -> String {
            let result = try await dispatcher.dispatch(
                name: "moot_file_memory", arguments: fileArgs(content: content))
            let text = result.objectValue?["content"]?.arrayValue?.first?
                .objectValue?["text"]?.stringValue ?? ""
            return text.split(separator: "\n").first?
                .split(separator: " ").last.map(String.init) ?? ""
        }

        // The dead memory is the walk target; it shares no words with the query.
        let deadContent = "XylophoneZebra secret project archive notes"
        let dead = try await fileOne(deadContent)
        // Anchor memory matches the query directly.
        let anchor = try await fileOne("Quarterly planning moved to Thursday confirmed")
        // Distractor to prevent trivial recall.
        _ = try await fileOne("bicycle tire pressure maintenance schedule")

        // Link dead → anchor so the walk can discover dead from anchor.
        // `relationship` names the tunnel kind (there is no `label` arg).
        _ = try await dispatcher.dispatch(
            name: "moot_link_memories",
            arguments: .object([
                "from_id": .string(dead),
                "to_id": .string(anchor),
                "relationship": .string("relates"),
            ]))

        // Withdraw the dead memory — state transition to .withdrawn, which
        // insertDefaults' .currentlyBelieve filter excludes.
        let withdrawResult = try await dispatcher.dispatch(
            name: "moot_withdraw_memory",
            arguments: .object(["memory_id": .string(dead)]))
        let withdrawText = withdrawResult.objectValue?["content"]?.arrayValue?.first?
            .objectValue?["text"]?.stringValue ?? ""
        #expect(withdrawText == "Withdrew memory.")
        #expect(withdrawResult.objectValue?["structuredContent"]?.objectValue?["data"] == .object([:]))

        let result = try await dispatcher.dispatch(
            name: "moot_recall_connected",
            arguments: .object([
                "query": .string("quarterly planning Thursday"),
                "filter": .string("unconfirmed"),
                "limit": .integer(10),
            ]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)
        // The dead memory's ID must NOT appear in structuredContent.data.results.
        let ids = resultIDs(result)
        #expect(!ids.contains(dead),
                "tombstoned row ID must be absent from connected recall; got IDs: \(ids)")
    }

    /// Gate invariant: a sensitivity-restricted memory linked by a tunnel to a
    /// live anchor must NOT appear in connected-recall results. The walk
    /// discovers the edge; the gated overload applies the insertDefaults ceiling
    /// of .sensitivityAtMost(.elevated), excluding .restricted rows.
    @Test func testConnectedRecallExcludesSensitivityRestrictedRows() async throws {
        let owner = OwnerCredentials(ownerIdentifier: "crg-sens")
        let kit = GeniusLocusKit()
        let handle = try await openEstate(in: kit, owner: owner)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        func fileOne(_ content: String) async throws -> String {
            let result = try await dispatcher.dispatch(
                name: "moot_file_memory", arguments: fileArgs(content: content))
            let text = result.objectValue?["content"]?.arrayValue?.first?
                .objectValue?["text"]?.stringValue ?? ""
            return text.split(separator: "\n").first?
                .split(separator: " ").last.map(String.init) ?? ""
        }

        // Anchor memory — matches the query.
        let anchor = try await fileOne("Annual performance review scheduling confirmed")
        // Distractor.
        _ = try await fileOne("grocery run Saturday morning")

        // Restricted memory — filed at .restricted sensitivity so the default
        // sensitivity ceiling (.elevated) blocks it from connected-recall hydration.
        let restrictedContent = "ConfidentialAardvark internal salary band information"
        let restricted = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string(restrictedContent),
                "subject": .string(String(restrictedContent.prefix(120))),
                "location": .string("recipe-tests"),
                "sensitivity": .string("restricted"),
            ]))
        let restrictedText = restricted.objectValue?["content"]?.arrayValue?.first?
            .objectValue?["text"]?.stringValue ?? ""
        let restrictedID = restrictedText.split(separator: "\n").first?
            .split(separator: " ").last.map(String.init) ?? ""
        #expect(!restrictedID.isEmpty, "restricted memory must be filed; got: \(restrictedText)")

        // Link restricted → anchor so the walk can reach it from anchor.
        // `relationship` names the tunnel kind (there is no `label` arg).
        _ = try await dispatcher.dispatch(
            name: "moot_link_memories",
            arguments: .object([
                "from_id": .string(restrictedID),
                "to_id": .string(anchor),
                "relationship": .string("relates"),
            ]))

        let result = try await dispatcher.dispatch(
            name: "moot_recall_connected",
            arguments: .object([
                "query": .string("annual performance review scheduling"),
                "filter": .string("unconfirmed"),
                "limit": .integer(10),
            ]))
        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)
        // The restricted memory's ID must NOT appear in results.
        let ids = resultIDs(result)
        #expect(!ids.contains(restrictedID),
                "restricted row ID must be absent from connected recall; got IDs: \(ids)")
    }
}
