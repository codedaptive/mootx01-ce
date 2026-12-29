#if os(macOS)
import Foundation
import Testing
@testable import ModelRuntimeKit

/// The breaker: children ended in a row with no work answered between them.
@Suite("MootAIChild breaker", .processQuiet(.shared))
struct MootAIChildBreakerTests: MootAIChildFixtures {

@Test("three children dead in a row open the breaker until the cooldown passes")
func deathsInARowOpenTheBreaker() async throws {
    let root = try scratch()
    defer { try? FileManager.default.removeItem(at: root) }
    let clock = UptimeClock()
    let mootai = try child("exit 1", in: root, uptime: { clock.now })
    await #expect(throws: MootAIFailure.self) {
        _ = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
    }
    #expect(await mootai.childLaunches() == 3)
    await #expect(throws: RuntimeFailure.unavailableBackend) {
        _ = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
    }
    #expect(await mootai.childLaunches() == 3)
    clock.advance(MootAIChild.cooldownSeconds + 1)
    await #expect(throws: MootAIFailure.self) {
        _ = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
    }
    #expect(await mootai.childLaunches() == 4)
    await #expect(throws: RuntimeFailure.unavailableBackend) {
        _ = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
    }
    #expect(await mootai.childLaunches() == 4)
    clock.advance(-1_000)
    await #expect(throws: MootAIFailure.self) {
        _ = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
    }
    #expect(await mootai.childLaunches() == 5)
}

/// A refusal that strikes on the first prediction, after a load that worked,
/// is the shape the abort takes most often. Each child answers its load and
/// aborts on the classification; a load answered is not work answered, so the
/// third death opens the breaker. Loads are requests 1, 3, 5.
@Test("children that load and then abort on every classification open the breaker")
func loadThenAbortOpensTheBreaker() async throws {
    let timing = ChildPhaseTiming()
    defer { timing.report("loadThenAbortOpensTheBreaker") }
    let root = try scratch()
    defer { try? FileManager.default.removeItem(at: root) }
    for (n, id) in [(1, 1), (2, 3), (3, 5)] { try frames([ack(UInt64(id))], in: root, "ack\(n).bin") }
    let mootai = try child(#"n=$(( $(/bin/cat "$0/n" 2>/dev/null || echo 0) + 1 )); echo $n > "$0/n"; "#
        + #"next; /bin/cat "$0/ack$n.bin"; next; kill -ABRT $$"#, in: root)
    timing.mark("backend-call")
    let backend = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
    timing.mark("backend-return")
    timing.mark("classification-1-call")
    await #expect(throws: MootAIFailure.self) { _ = try await backend.classify(request()) }
    timing.mark("classification-1-return")
    timing.mark("classification-2-call")
    await #expect(throws: RuntimeFailure.unavailableBackend) { _ = try await backend.classify(request()) }
    timing.mark("classification-2-return")
    timing.mark("classification-3-call")
    await #expect(throws: RuntimeFailure.unavailableBackend) { _ = try await backend.classify(request()) }
    timing.mark("classification-3-return")
    #expect(await mootai.childLaunches() == 3)
}
}
#endif
