// AriaV2MemoryMutationsTests+ServiceMutations.swift: erase confirmation, the service's
// link, review, update, withdraw, erase and move replies, and user-only activation.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
import Testing
@testable import AriaMCP

extension AriaV2MemoryMutationsTests {
    @Test("erase requires boolean true before the lower expunge")
    func eraseRejectsInvalidConfirmationWithoutExpunging() async throws {
        let fixture = try await makeFixture()
        let target = try await fixture.kit.capture(fixture.handle, frame(content: "must survive rejected erase"), now: fixtureCaptureInstant)
        let memoryID = try #require(UUID(uuidString: target.id))
        let invalidArguments: [JSONValue] = [
            .object(["memory_id": .string(memoryID.uuidString)]),
            .object(["memory_id": .string(memoryID.uuidString), "confirmation": .bool(false)]),
            .object(["memory_id": .string(memoryID.uuidString), "confirmation": .string("no")]),
            .object(["memory_id": .string(memoryID.uuidString), "confirmation": .array([])]),
        ]

        for arguments in invalidArguments {
            do {
                _ = try await fixture.service.erase(arguments: arguments)
                Issue.record("erase accepted invalid confirmation: \(arguments)")
            } catch let error as JSONRPCError {
                #expect(error.code == JSONRPCErrorCode.invalidParams)
            }

            let surviving = (try await fixture.kit.allDrawers(in: fixture.handle)).first { $0.id == target.id }
            #expect(surviving?.tombstonedAt == nil, "invalid confirmation must not reach expunge")
        }
    }

    @Test("typed mutation service links and reviews through the GLK tunnel boundary")
    func directlyMutatesLinksAndReviews() async throws {
        let fixture = try await makeFixture()
        let first = try await fixture.kit.capture(fixture.handle, frame(content: "first"), now: fixtureCaptureInstant)
        let second = try await fixture.kit.capture(fixture.handle, frame(content: "second"), now: fixtureCaptureInstant)
        let firstID = try #require(UUID(uuidString: first.id))
        let secondID = try #require(UUID(uuidString: second.id))

        let confirm = try await fixture.service.confirm(arguments: .object(["memory_id": .string(firstID.uuidString.uppercased())]))
        #expect(data(confirm)?.isEmpty == true, "\(confirm)")
        // content[0].text parity (the Rust port renders the same text).
        #expect(contentText(confirm) == "Confirmed memory.",
            "moot_confirm_memory content[0].text; got: \(String(describing: contentText(confirm)))")

        let link = try await fixture.service.link(arguments: .object([
            "from_id": .string(firstID.uuidString), "to_id": .string(secondID.uuidString), "relationship": .string("contradicts"),
        ]))
        #expect(data(link)?["from_id"] == nil)
        #expect(data(link)?["to_id"] == nil)
        #expect(data(link)?["kind"] == nil)
        let tunnelID = try #require(data(link)?["tunnel_id"]?.stringValue)
        #expect(data(link)?["lifecycle"] == .string("active"))
        // content[0].text parity (the Rust port renders the same text).
        #expect(contentText(link) == "Linked memories with tunnel \(tunnelID).",
            "moot_link_memories content[0].text (active); got: \(String(describing: contentText(link)))")

        let proposed = try await fixture.kit.captureTunnel(fixture.handle, TunnelCaptureFrame(
            sourceWing: "Inbox", sourceRoom: "Inbox",
            targetWing: "Inbox", targetRoom: "Inbox",
            label: "reviewable typed service proposal", addedBy: "test",
            sourceDrawerId: first.id, targetDrawerId: second.id,
            kind: .contradicts, originClass: .derived, lifecycle: .proposed), now: fixtureCaptureInstant)

        let review = try await fixture.service.review(arguments: .object([
            "tunnel_id": .string(proposed.id), "decision": .string("accept"),
            "note": .string("approved by typed service"),
        ]))
        #expect(data(review)?.isEmpty == true, "\(review)")
        let settled = try #require(try await fixture.kit.getTunnel(in: fixture.handle, id: proposed.id))
        #expect(settled.lifecycle == .active)
        #expect(settled.ext == "{\"reviewedBy\":\"user\"}")

        // moot_update_memory content[0].text parity.
        let updateTarget = try await fixture.kit.capture(fixture.handle, frame(content: "update-target"), now: fixtureCaptureInstant)
        let updateTargetID = try #require(UUID(uuidString: updateTarget.id))
        let update = try await fixture.service.update(arguments: .object([
            "memory_id": .string(updateTargetID.uuidString), "mutation": .string("confirm"),
        ]))
        #expect(contentText(update) == "Updated memory.",
            "moot_update_memory content[0].text; got: \(String(describing: contentText(update)))")

        // moot_withdraw_memory content[0].text parity.
        let withdrawTarget = try await fixture.kit.capture(fixture.handle, frame(content: "withdraw-target"), now: fixtureCaptureInstant)
        let withdrawTargetID = try #require(UUID(uuidString: withdrawTarget.id))
        let withdraw = try await fixture.service.withdraw(arguments: .object([
            "memory_id": .string(withdrawTargetID.uuidString),
        ]))
        #expect(contentText(withdraw) == "Withdrew memory.",
            "moot_withdraw_memory content[0].text; got: \(String(describing: contentText(withdraw)))")

        // moot_erase_memory content[0].text parity (full): "Tombstoned memory." (eraseText)
        let eraseTarget = try await fixture.kit.capture(fixture.handle, frame(content: "erase-target"), now: fixtureCaptureInstant)
        let eraseTargetID = try #require(UUID(uuidString: eraseTarget.id))
        let erase = try await fixture.service.erase(arguments: .object([
            "memory_id": .string(eraseTargetID.uuidString), "confirmation": .bool(true),
        ]))
        #expect(contentText(erase) == "Tombstoned memory.",
            "moot_erase_memory content[0].text (full); got: \(String(describing: contentText(erase)))")

        // moot_move_memory content[0].text parity.
        let moveTarget = try await fixture.kit.capture(fixture.handle, frame(content: "move-target"), now: fixtureCaptureInstant)
        let moveTargetID = try #require(UUID(uuidString: moveTarget.id))
        let move = try await fixture.service.move(arguments: .object([
            "memory_id": .string(moveTargetID.uuidString), "wing": .string("Archive"), "room": .string("Moved"),
        ]))
        #expect(contentText(move) == "Moved memory.",
            "moot_move_memory content[0].text; got: \(String(describing: contentText(move)))")
    }

    @Test("authenticated non-user reviewer cannot activate a proposed tunnel")
    func nonUserReviewerCannotAccept() async throws {
        let storage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: .init(ownerIdentifier: "mutation-test"), identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixtureCaptureInstant)
        let context = AriaV2MemoryOperationContext(
            estateID: handle.estateUUID, callerID: "authenticated-model", serverIdentity: "test-server",
            now: { Date(timeIntervalSince1970: 1_700_000_000) })
        let service = AriaV2MemoryMutations(kit: kit, handle: handle, context: context)
        let proposed = try await kit.captureTunnel(handle, TunnelCaptureFrame(
            sourceWing: "Inbox", sourceRoom: "Inbox",
            targetWing: "Inbox", targetRoom: "Inbox",
            label: "user-only activation", addedBy: "test",
            kind: .contradicts, originClass: .derived, lifecycle: .proposed), now: fixtureCaptureInstant)

        do {
            let result = try await service.review(arguments: .object([
                "tunnel_id": .string(proposed.id), "decision": .string("accept"),
            ]))
            let message = "Edge activation is user-only: the authenticated reviewer may use 'endorse' or 'reject'."
            #expect(result.objectValue?["isError"] == .bool(true))
            #expect(result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"] == .string(message))
            #expect(result.objectValue?["structuredContent"]?.objectValue?["meta"] == .object([
                "effect": .string("write"), "completeness": .string("incomplete"),
            ]))
            #expect(result.objectValue?["structuredContent"]?.objectValue?["error"] == .object([
                "code": .string("invalid_argument"), "message": .string(message), "retryable": .bool(false),
                "data": .object(["code": .string("invalid_argument"), "path": .string("$.decision"),
                                 "message": .string(message), "allowed": .array([.string("endorse"), .string("reject")])]),
            ]))
        } catch {
            Issue.record("Expected a refusal envelope, got thrown error: \(error)")
        }
        let unchanged = try #require(try await kit.getTunnel(in: handle, id: proposed.id))
        #expect(unchanged.lifecycle == .proposed)
    }
}
