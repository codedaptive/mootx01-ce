#if os(macOS)
import Foundation
import Testing
@testable import ModelRuntimeKit

@Suite("MootAIChild start units", .processQuiet(.shared))
struct MootAIChildStartUnitTests: MootAIChildFixtures {
    @Test("same model and unit share a child, different units do not")
    func exchangeByUnit() async throws {
        let root = try scratch()
        defer { try? FileManager.default.removeItem(at: root) }
        for id in 1...4 { try frames([ack(UInt64(id))], in: root, "answer-\(id)") }
        let script = #"""
        echo "$@" >> "$0/arguments"
        while :; do
          set -- $(/bin/dd bs=1 count=4 2>/dev/null | /usr/bin/od -An -tu1)
          [ $# -eq 4 ] || exit 0
          body=$(/bin/dd bs=1 count=$(( ($1 << 24) | ($2 << 16) | ($3 << 8) | $4 )) 2>/dev/null)
          id=${body#*\"requestId\":}; id=${id%%[!0-9]*}
          /bin/cat "$0/answer-$id"
        done
        """#
        let mootai = try child(script, in: root)
        let build: @Sendable (UInt64) -> MootAIProtocol.Request = { id in
            .init(protocolVersion: MootAIProtocol.version, requestID: id,
                  encode: .init(model: "m", textKind: .span, texts: ["x"]))
        }
        _ = try await mootai.exchange(model: "m", startUnit: .gpu, timeoutSeconds: 3, answersWork: true, build)
        _ = try await mootai.exchange(model: "m", startUnit: .gpu, timeoutSeconds: 3, answersWork: true, build)
        _ = try await mootai.exchange(model: "m", timeoutSeconds: 3, answersWork: true, build)
        _ = try await mootai.exchange(model: "m", startUnit: .neuralEngine, timeoutSeconds: 3, answersWork: true, build)
        #expect(await mootai.childLaunches() == 2)
        #expect(try String(contentsOf: root.appendingPathComponent("arguments"), encoding: .utf8) == "--start-unit gpu\n\n")
        _ = await mootai.stopIfUnused()
    }

    @Test("idle exit restores the requested unit after a death moved it down")
    func idleRestoresRequestedUnit() async throws {
        let root = try scratch()
        defer { try? FileManager.default.removeItem(at: root) }
        for id in 1...8 { try frames([ack(UInt64(id))], in: root, "answer-\(id)") }
        let script = #"""
        echo "$@" >> "$0/arguments"
        if [ ! -e "$0/died" ]; then /usr/bin/touch "$0/died"; next; exit 1; fi
        while :; do
          set -- $(/bin/dd bs=1 count=4 2>/dev/null | /usr/bin/od -An -tu1)
          [ $# -eq 4 ] || exit 0
          body=$(/bin/dd bs=1 count=$(( ($1 << 24) | ($2 << 16) | ($3 << 8) | $4 )) 2>/dev/null)
          id=${body#*\"requestId\":}; id=${id%%[!0-9]*}
          /bin/cat "$0/answer-$id"
        done
        """#
        let mootai = try child(script, in: root, limits: MootAIChildLimits(idleSeconds: 1))
        let build: @Sendable (UInt64) -> MootAIProtocol.Request = { id in
            .init(protocolVersion: MootAIProtocol.version, requestID: id,
                  encode: .init(model: "m", textKind: .span, texts: ["x"]))
        }
        _ = try await mootai.exchange(model: "m", startUnit: .gpu, timeoutSeconds: 3, answersWork: true, build)
        let model = try #require(mootai.modelChild("m", startUnit: .gpu))
        let deadline = ContinuousClock.now.advanced(by: .seconds(5))
        while await model.isRunning() {
            try #require(ContinuousClock.now < deadline)
            try await Task.sleep(for: .milliseconds(10))
        }
        _ = try await mootai.exchange(model: "m", startUnit: .gpu, timeoutSeconds: 3, answersWork: true, build)
        #expect(try String(contentsOf: root.appendingPathComponent("arguments"), encoding: .utf8)
                == "--start-unit gpu\n--start-unit cpu\n--start-unit gpu\n")
        #expect(await mootai.childLaunches() == 3)
        _ = await mootai.stopIfUnused()
    }

    @Test("a dead answer fails with its text and the next child keeps its unit")
    func deadAnswerRestartsOnSameUnit() async throws {
        let root = try scratch()
        defer { try? FileManager.default.removeItem(at: root) }
        try frames([MootAIProtocol.Response.failure(requestID: 1, error: "broken model", errorCode: "dead")], in: root, "dead")
        try frames([ack(2)], in: root, "answer")
        let mootai = try child(#"echo "$@" >> "$0/arguments"; next; if [ ! -e "$0/started" ]; then /usr/bin/touch "$0/started"; /bin/cat "$0/dead"; else /bin/cat "$0/answer"; fi; exec /bin/cat > /dev/null"#, in: root)
        let build: @Sendable (UInt64) -> MootAIProtocol.Request = { id in
            .init(protocolVersion: MootAIProtocol.version, requestID: id,
                  encode: .init(model: "m", textKind: .span, texts: ["x"]))
        }
        await #expect(throws: MootAIFailure.inferenceFailed("broken model")) {
            _ = try await mootai.exchange(model: "m", startUnit: .gpu, timeoutSeconds: 3, answersWork: true, build)
        }
        _ = try await mootai.exchange(model: "m", startUnit: .gpu, timeoutSeconds: 3, answersWork: true, build)
        #expect(await mootai.childLaunches() == 2)
        #expect(try String(contentsOf: root.appendingPathComponent("arguments"), encoding: .utf8)
                == "--start-unit gpu\n--start-unit gpu\n")
        _ = await mootai.stopIfUnused()
    }

    @Test("a dead answer resends the other in-flight work on the same unit")
    func deadAnswerResendsOtherInFlightWork() async throws {
        let root = try scratch()
        defer { try? FileManager.default.removeItem(at: root) }
        try frames([MootAIProtocol.Response.failure(requestID: 2, error: "encoder broke", errorCode: "dead")], in: root, "dead")
        try frames([ack(3)], in: root, "resent")
        let mootai = try child(#"echo "$@" >> "$0/arguments"; if [ -e "$0/started" ]; then next; /bin/cat "$0/resent"; else /usr/bin/touch "$0/started"; next; next; /bin/cat "$0/dead"; fi; /bin/cat > /dev/null"#, in: root)
        let build: @Sendable (UInt64) -> MootAIProtocol.Request = { id in
            .init(protocolVersion: MootAIProtocol.version, requestID: id,
                  encode: .init(model: "m", textKind: .span, texts: ["x"]))
        }
        let first = Task { try await mootai.exchange(model: "m", startUnit: .gpu, timeoutSeconds: 3, answersWork: true, build) }
        defer { first.cancel() }
        let deadline = ContinuousClock.now.advanced(by: .seconds(5))
        while await mootai.modelChild("m", startUnit: .gpu)?.requestsInFlight() != 1 {
            try #require(ContinuousClock.now < deadline)
            try await Task.sleep(for: .milliseconds(10))
        }
        await #expect(throws: MootAIFailure.inferenceFailed("encoder broke")) {
            _ = try await mootai.exchange(model: "m", startUnit: .gpu, timeoutSeconds: 3, answersWork: true, build)
        }
        #expect(try await first.value.requestID == 3)
        #expect(await mootai.childLaunches() == 2)
        #expect(try String(contentsOf: root.appendingPathComponent("arguments"), encoding: .utf8)
                == "--start-unit gpu\n--start-unit gpu\n")
        _ = await mootai.stopIfUnused()
    }

    @Test("model runs arm a watchdog only after the model is loaded", arguments: [true, false])
    func modelRunWatchdog(_ encode: Bool) async throws {
        let root = try scratch()
        defer { try? FileManager.default.removeItem(at: root) }
        var first = ack(1)
        first.loadState = [ModelLoadStatus(model: "m", state: .running, unit: .gpu)]
        try frames([first], in: root, "first")
        try frames([ack(2)], in: root, "second")
        let mootai = try child(#"next; /usr/bin/touch "$0/first-wait"; while [ ! -e "$0/release-first" ]; do /bin/sleep 0.02; done; /bin/cat "$0/first"; next; /usr/bin/touch "$0/second-wait"; while [ ! -e "$0/release-second" ]; do /bin/sleep 0.02; done; /bin/cat "$0/second"; exec /bin/cat > /dev/null"#, in: root)
        let build: @Sendable (UInt64) -> MootAIProtocol.Request = { id in
            encode
                ? .init(protocolVersion: MootAIProtocol.version, requestID: id,
                        encode: .init(model: "m", textKind: .span, texts: ["x", "y"]))
                : .init(protocolVersion: MootAIProtocol.version, requestID: id,
                        score: .init(model: "m", query: "q", passages: ["x", "y"]))
        }
        let firstRun = Task { try await mootai.exchange(model: "m", startUnit: .gpu, timeoutSeconds: 3, answersWork: true, build) }
        defer {
            FileManager.default.createFile(atPath: root.appendingPathComponent("release-first").path, contents: nil)
            FileManager.default.createFile(atPath: root.appendingPathComponent("release-second").path, contents: nil)
            firstRun.cancel()
        }
        try #require(await appears(root.appendingPathComponent("first-wait"), within: 5))
        let model = try #require(mootai.modelChild("m", startUnit: .gpu))
        #expect(await model.watchdogTimeouts() == [nil])
        try Data().write(to: root.appendingPathComponent("release-first"))
        _ = try await firstRun.value
        let secondRun = Task { try await mootai.exchange(model: "m", startUnit: .gpu, timeoutSeconds: 3, answersWork: true, build) }
        defer { secondRun.cancel() }
        try #require(await appears(root.appendingPathComponent("second-wait"), within: 5))
        #expect(await model.watchdogTimeouts() == [70])
        try Data().write(to: root.appendingPathComponent("release-second"))
        _ = try await secondRun.value
        _ = await mootai.stopIfUnused()
    }
}
#endif
