import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import Testing
@testable import AriaMCP

extension AriaV2MemoryMutationsTests {
    @Test("a typed discipline violation without gate text is mutation_unavailable without leaking its reason")
    func typedDisciplineViolationWithoutGateTextIsMutationUnavailable() async throws {
        let fixture = try await makeFixture()
        let stored = try await fixture.kit.capture(fixture.handle, frame(content: "already active"), now: fixtureCaptureInstant)
        let before = try #require(try await fixture.kit.drawerById(in: fixture.handle, rowID: stored.id))
        #expect(before.state == .active)

        let thrown = await #expect(throws: VerbError.self) {
            try await fixture.kit.mutate(fixture.handle, MutateFrame(rowID: stored.id, kind: .revive), now: fixtureCaptureInstant)
        }
        guard case .disciplineViolation(let verb, let from, let to, let reason)? = thrown else {
            Issue.record("expected GLK disciplineViolation, got \(String(describing: thrown))")
            return
        }
        #expect(verb == "mutate")
        #expect(from == State.active.rawValue)
        #expect(to == State.active.rawValue)
        #expect(reason.contains("already live"))
        #expect(!reason.contains("illegal state transition: "))

        let memoryID = try #require(UUID(uuidString: stored.id)).uuidString
        let reply = try await fixture.service.update(arguments: .object([
            "memory_id": .string(memoryID), "mutation": .string("revive")]))
        let error = try #require(reply.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
        let message = "The requested mutation is unavailable in the selected estate."
        #expect(reply.objectValue?["isError"] == .bool(true))
        #expect(error["code"] == .string("mutation_unavailable"))
        #expect(error["message"] == .string(message))
        #expect(error["retryable"] == .bool(false))
        #expect(contentText(reply) == message)
        let wire = String(decoding: try reply.encoded(), as: UTF8.self)
        for fragment in [reason, "already live", "revive:", "Cluster-B", "historical"] {
            #expect(!wire.contains(fragment), "the complete reply must not leak \(fragment)")
        }
    }

    @Test("a typed discipline violation with gate text is gate_refused through the serializable mutation")
    func typedDisciplineViolationWithGateTextIsGateRefused() async throws {
        let storage = WriteFaultStorage()
        let fixture = try await makeFixture(storage: storage)
        let stored = try await fixture.kit.capture(fixture.handle, frame(content: "accepted, then injected rejection"), now: fixtureCaptureInstant)
        try await fixture.kit.mutate(fixture.handle, MutateFrame(rowID: stored.id, kind: .correctTrust(.canonical)), now: fixtureCaptureInstant)
        try await fixture.kit.mutate(fixture.handle, MutateFrame(rowID: stored.id, kind: .accept), now: fixtureCaptureInstant)
        #expect(await storage.failure.serializableThrowCount == 0)

        // Prove the storage fault is remapped to the typed GLK case, not just
        // an untyped error whose description happens to contain the sentinel.
        await storage.failure.arm()
        let thrown = await #expect(throws: VerbError.self) {
            try await fixture.kit.mutate(fixture.handle, MutateFrame(rowID: stored.id, kind: .reject), now: fixtureCaptureInstant)
        }
        guard case .disciplineViolation(let verb, let from, let to, let reason)? = thrown else {
            Issue.record("expected GLK disciplineViolation, got \(String(describing: thrown))")
            return
        }
        #expect(verb == "mutate")
        #expect(from == State.accepted.rawValue)
        #expect(to == State.rejected.rawValue)
        #expect(reason == "illegal state transition: accepted --reject-->")
        #expect(await storage.failure.serializableThrowCount == 1)

        // Rearm the one-shot fault for the actual client call.
        await storage.failure.arm()
        let memoryID = try #require(UUID(uuidString: stored.id)).uuidString
        let reply = try await fixture.service.update(arguments: .object([
            "memory_id": .string(memoryID), "mutation": .string("reject")]))
        #expect(await storage.failure.serializableThrowCount == 2)
        let error = try #require(reply.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
        let message = "reject failed: accepted memories are audit-grade and cannot be rejected or erased by an agent; supersede or withdraw it instead; only the estate owner can remove it; ask the owner rather than act for them"
        #expect(reply.objectValue?["isError"] == .bool(true))
        #expect(error["code"] == .string("gate_refused"))
        #expect(error["message"] == .string(message))
        #expect(error["retryable"] == .bool(false))
        #expect(contentText(reply) == message)
        let after = try #require(try await fixture.kit.drawerById(in: fixture.handle, rowID: stored.id))
        #expect(after.state == .accepted)
    }

    @Test("a sensitivity correction whose injected violation is not the S-40 shape stays mutation_unavailable")
    func nonS40DisciplineViolationStaysMutationUnavailable() async throws {
        // The reason LocusKit raises for a correction on a non-active drawer.
        let s40Reason = "adjective correction refused: the drawer is not active"
        // Injected (from, to) pairs. None has the S-40 shape, which is from == to
        // on a non-active state: 18 to 0 has from != to, 0 to 0 has from == to on
        // the active state, and 5 to 5 has from == to on a value that is no named state.
        let shapes: [(from: Int, to: Int)] = [
            (State.withdrawn.rawValue, State.active.rawValue),
            (State.active.rawValue, State.active.rawValue),
            (5, 5),
        ]
        // Reuse estate setup; each vector gets a fresh drawer and a one-shot fault.
        let storage = WriteFaultStorage()
        let fixture = try await makeFixture(storage: storage)
        for shape in shapes {
            let label = "(\(shape.from) to \(shape.to))"
            let throwsBefore = await storage.failure.serializableThrowCount
            // The drawer is active and the correction names a different tier, so
            // the correction reaches its serializable write and the fault fires there.
            let stored = try await fixture.kit.capture(fixture.handle, frame(content: "injected \(label)"), now: fixtureCaptureInstant)
            let memoryID = try #require(UUID(uuidString: stored.id)).uuidString
            let bitmapBefore = try #require(try await fixture.kit.drawerById(in: fixture.handle, rowID: stored.id)).adjectiveBitmap

            await storage.failure.arm(from: shape.from, to: shape.to, reason: s40Reason)
            let reply = try await fixture.service.update(arguments: .object([
                "memory_id": .string(memoryID),
                "mutation": .string("correct_sensitivity"),
                "sensitivity": .string("elevated"),
            ]))

            #expect(await storage.failure.serializableThrowCount == throwsBefore + 1,
                    "the injected violation must fire once in the correction's write \(label)")
            #expect(reply.objectValue?["isError"] == .bool(true), "\(label) got: \(reply)")
            let error = reply.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue
            #expect(error?["code"] == .string("mutation_unavailable"), "\(label) got: \(reply)")
            let bitmapAfter = try #require(try await fixture.kit.drawerById(in: fixture.handle, rowID: stored.id)).adjectiveBitmap
            #expect(bitmapAfter == bitmapBefore, "a refused correction must write nothing \(label)")
        }
    }

    @Test("an S-40 discipline violation is gate_refused through the serializable correction")
    func s40DisciplineViolationIsGateRefusedThroughTheLower() async throws {
        let storage = WriteFaultStorage()
        let fixture = try await makeFixture(storage: storage)
        // An active drawer reaches the serializable write, where the typed fault
        // supplies the non-active state independently of the stored drawer.
        let stored = try await fixture.kit.capture(fixture.handle, frame(content: "injected withdrawn correction"), now: fixtureCaptureInstant)
        let before = try #require(try await fixture.kit.drawerById(in: fixture.handle, rowID: stored.id))
        #expect(before.state == .active)
        let memoryID = try #require(UUID(uuidString: stored.id)).uuidString

        await storage.failure.arm(
            from: State.withdrawn.rawValue, to: State.withdrawn.rawValue,
            reason: "adjective correction refused: the drawer is not active")
        let reply = try await fixture.service.update(arguments: .object([
            "memory_id": .string(memoryID),
            "mutation": .string("correct_sensitivity"),
            "sensitivity": .string("elevated"),
        ]))

        #expect(await storage.failure.serializableThrowCount == 1)
        #expect(reply.objectValue?["isError"] == .bool(true))
        let error = try #require(reply.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
        let message = "correct_sensitivity failed: the memory's current state (withdrawn) does not allow this mutation; check it with moot_memory_search"
        #expect(error["code"] == .string("gate_refused"))
        #expect(error["message"] == .string(message))
        #expect(error["retryable"] == .bool(false))
        #expect(contentText(reply) == message)
        let after = try #require(try await fixture.kit.drawerById(in: fixture.handle, rowID: stored.id))
        #expect(after.adjectiveBitmap == before.adjectiveBitmap)
    }
}
