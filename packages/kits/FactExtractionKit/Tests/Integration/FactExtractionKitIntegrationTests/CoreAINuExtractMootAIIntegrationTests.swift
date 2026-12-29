import FactExtractionKit
import FactExtractionKitTestSupport
import Foundation
#if canImport(Darwin)
import Darwin
#endif
@testable import ModelRuntimeKit
import Testing
@testable import FactExtractionKitProviders

// The Tiny extractor's tests that start a real mootai child (scripted `/bin/sh`
// processes), so they belong in the integration group (rule 11). The unit
// tests of the same extractor are in
// `Tests/FactExtractionKitTests/CoreAINuExtractFactExtractorTests.swift`.

#if os(macOS)
// The Tiny extractor over the process's mootai child (`init(child:…)`), the
// host the product's runtime factory builds it on, against scripted `/bin/sh`
// children that read each request frame before they answer it.

/// A runtime factory over a scripted mootai child, with closures shaped like
/// the product's `ProcessModelRuntime.tinyFactory` (apps/mootx01): the product
/// constructs the process-wide child and builds `CoreAINuExtractFactExtractor(child:)`.
/// A shaped prompt crosses to the child and back; the extractor reports the
/// child's memory; its unload stops the child hosting it, and a child left
/// hosting nothing exits.
@Test("the runtime factory runs the Tiny extractor in the mootai child and its unload ends the hosting")
func tinyOverMootAIThroughTheRuntimeFactory() async throws {
    let root = try tinyScratch()
    defer { try? FileManager.default.removeItem(at: root) }
    let output = try answerFile([.rawSuccess(requestID: 1, output: #"{"age": []}"#)], in: root, "output.bin")
    // The answering process measures as the child: it is exec'd before it answers, so the
    // memory read right after the answer never meets the shell mid-exec.
    let child = try scriptedMootAI(#"next; exec /bin/cat "$0" -"#, file: output)
    let tokenizer = root.appendingPathComponent("tokenizer.json")
    let extractor = try tinyClient(over: child, root: root)
    let asset = ModelAsset(name: "tokenizer.json", path: tokenizer.path,
        sha256: "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a", bytes: 2)
    func descriptor(_ packageID: String) -> ModelPackageDescriptor {
        ModelPackageDescriptor(packageID: packageID, checkpointRevision: "test", assets: [asset], tokenizerHash: "",
            architecture: "nuextract-coreai-tiny", precision: "q8", backendABI: "coreai-nuextract-v3", adapterVersion: "v",
            supportedTaskKinds: ["structured-generation"], languages: ["en"], inputLimit: 64, outputLimit: 64,
            installedBytes: 2, estimatedPeakBytes: 2)
    }
    let descriptor = descriptor(try descriptor("").derivedPackageID())
    let factory = NuExtractRuntimeBackendFactory(makeExtractor: { _ in extractor },
        unload: { extractor in if let worker = extractor as? CoreAINuExtractFactExtractor { await worker.unload() } },
        observedMemory: { extractor, now in
            RuntimeMemorySample(residentBytes: nil,
                workerBytes: await (extractor as? CoreAINuExtractFactExtractor)?.workerResidentBytes(), sampledAt: now)
        })
    let backend = try await factory.load(descriptor: descriptor)
    let prompt = try JSONSerialization.data(withJSONObject: ["prompt": "p",
        "budget": ["maximumInputTokens": 64, "maximumChunks": 1, "maximumFacts": 1]])
    let generation = try await backend.generate(StructuredGenerationRequest(requestID: UUID(), renderedInput: prompt,
        maximumOutputTokens: 64, deadline: Date(timeIntervalSinceNow: 60)))
    let answered = try #require(try JSONSerialization.jsonObject(with: generation.bytes) as? [String: Any])
    #expect(answered["rawOutput"] as? String == #"{"age": []}"#)
    #expect(await child.childLaunches() == 1)
    #expect(await child.currentHosting().workerArguments != nil)
    #expect(await backend.observedMemory(now: Date()).workerBytes != nil)
    await backend.unload()
    #expect(await child.currentHosting().workerArguments == nil)
    #expect(await child.health() == nil)
    #expect(await backend.observedMemory(now: Date()).workerBytes == nil)
}

/// An engine's own typed timeout leaves the mootai child: only the watchdog
/// gives it up. The child answers request 1 with a timeout and request 2
/// with an output.
@Test("an engine's own timeout keeps the mootai child")
func engineTimeoutKeepsTheMootAIChild() async throws {
    let timing = ChildPhaseTiming()
    defer { timing.report("engineTimeoutKeepsTheMootAIChild") }
    let root = try tinyScratch()
    defer { try? FileManager.default.removeItem(at: root) }
    let timeout = try answerFile([.failure(requestID: 1, error: "shaped generation deadline elapsed", errorCode: "timedOut")],
        in: root, "timeout.bin")
    _ = try answerFile([.rawSuccess(requestID: 2, output: #"{"age": []}"#)], in: root, "output.bin")
    let child = try scriptedMootAI(#"next; /bin/cat "$0"; next; /bin/cat "$(/usr/bin/dirname "$0")/output.bin"; exec /bin/cat > /dev/null"#,
                                  file: timeout)
    let client = try tinyClient(over: child, root: root)
    let budget = FactWorkBudget(maximumInputTokens: 6144, maximumChunks: 1, maximumFacts: 4)
    timing.mark("timeout-generation-call")
    await #expect(throws: FactExtractionError.timedOut("shaped generation deadline elapsed")) {
        _ = try await client.generatePrompt("prompt", budget: budget)
    }
    timing.mark("timeout-generation-return")
    timing.mark("generation-call")
    #expect(try await client.generatePrompt("prompt", budget: budget) == #"{"age": []}"#)
    timing.mark("generation-return")
    #expect(await client.loadGeneration() == 1)
    #expect(await child.childLaunches() == 1)
    timing.mark("shutdown-call")
    await client.shutdown()
    timing.mark("shutdown-return")
}

@Test("an unresponsive Tiny request times out and its mootai child is reaped")
func unresponsiveMootAIChildTimesOutAndIsReaped() async throws {
    let root = try tinyScratch()
    defer { try? FileManager.default.removeItem(at: root) }
    let pidFile = root.appendingPathComponent("child.pid")
    // S-360: writing the pid before reading the raw request narrows the race with
    // a slow shell start, as the Rust twin does; it does not guarantee the write.
    // This wedges a raw request, not a load; exec keeps the recorded pid for the reap check.
    let child = try scriptedMootAI(#"printf '%s' "$$" > "$0"; next; exec /bin/sleep 30"#, file: pidFile)
    // S-360: the Rust twin's request watchdog budget.
    let client = try tinyClient(over: child, root: root, requestTimeoutSeconds: 3)
    let start = ContinuousClock.now
    do {
        _ = try await client.generatePrompt("prompt", budget: FactWorkBudget(
            maximumInputTokens: 64, maximumChunks: 1, maximumFacts: 1))
        Issue.record("an unresponsive mootai child returned success")
    } catch FactExtractionError.timedOut { }
    // S-360: the Rust twin's timeout-plus-reap margin accompanies its 3 s fixture.
    #expect(start.duration(to: .now) < .seconds(8))
    let pid = try #require(Int32(try String(contentsOf: pidFile, encoding: .utf8)))
    #expect(await child.childLaunches() == 1)
    #expect(await child.health() == nil)
    #expect(await client.workerResidentBytes() == nil)
    // A zombie still has a PID; ESRCH proves the process has actually been reaped.
    #expect(Darwin.kill(pid, 0) == -1)
    #expect(errno == ESRCH)
    await client.shutdown()
}

@Test("mootai is handed the extractor's options, the prefill shape among them, after --")
func mootaiGetsThePrefillShape() async throws {
    let root = try tinyScratch()
    defer { try? FileManager.default.removeItem(at: root) }
    let arguments = root.appendingPathComponent("arguments.txt")
    // The child records its arguments ($0 is the file) before sleeping without an answer.
    // The 0.5 s timeout gives this small shell write an empirical startup budget,
    // not a guarantee; a missed write is a flake finding under S-336, not a reason
    // to restore a fixed wait (S-361).
    let extractor = try tinyClient(over: try scriptedMootAI(#"printf '%s\n' "$@" > "$0"; exec /bin/sleep 30"#, file: arguments),
                                   root: root, prefillTokens: 777, requestTimeout: 0.5)
    do {
        _ = try await extractor.extract(FactExtractionRequest(
            sourceID: "source", sourceDigest: "digest", sourceText: "hello",
            eligibleSourceSpans: [], maximumFacts: 4))
        Issue.record("an unresponsive child returned success")
    } catch FactExtractionError.timedOut { }
    let recorded = try String(contentsOf: arguments, encoding: .utf8).split(separator: "\n").map(String.init)
    let separator = try #require(recorded.firstIndex(of: "--"))
    let flag = try #require(recorded.firstIndex(of: "--prefill-tokens"))
    #expect(flag > separator && recorded[flag + 1] == "777")
}
#endif
