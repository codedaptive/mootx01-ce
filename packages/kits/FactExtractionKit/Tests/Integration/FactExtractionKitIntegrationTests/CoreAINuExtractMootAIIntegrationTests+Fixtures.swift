import FactExtractionKit
import Foundation
@testable import ModelRuntimeKit
import Synchronization
@testable import FactExtractionKitProviders

/// Test-side elapsed checkpoints for S-358 evidence: `mark` records one and
/// `report` prints them.
final class ChildPhaseTiming: Sendable {
    private let started = ContinuousClock.now
    private let phases = Mutex<[(String, TimeInterval)]>([])

    /// Record a checkpoint as elapsed time from test entry, including across tasks.
    func mark(_ phase: String) {
        let components = started.duration(to: .now).components
        let elapsed = Double(components.seconds) + Double(components.attoseconds) / 1e18
        phases.withLock { $0.append((phase, elapsed)) }
    }

    /// Emit one stdout line in stable elapsed order, including the last checkpoint on failure.
    func report(_ test: String) {
        mark("test-exit")
        let checkpoints = phases.withLock { $0 }.sorted { $0.1 < $1.1 }.map { phase, elapsed in
            "\(phase) \(String(format: "%.3fs", elapsed))"
        }.joined(separator: ", ")
        print("phase-timing \(test): \(checkpoints)")
    }
}

#if os(macOS)
/// Reads one frame from stdin (its 4-byte big-endian length, then its body),
/// so a scripted child answers a request only after reading it; exits quietly
/// at end of file.
private let nextFrame = #"next() { set -- $(/bin/dd bs=1 count=4 2>/dev/null | /usr/bin/od -An -tu1); "#
    + #"[ $# -eq 4 ] || exit 0; /bin/dd bs=1 count=$(( ($1 << 24) | ($2 << 16) | ($3 << 8) | $4 )) of=/dev/null 2>/dev/null; }; "#

/// A mootai child of `/bin/sh` running `script` with `file` as `$0`.
func scriptedMootAI(_ script: String, file: URL) throws -> MootAIChild {
    try MootAIChild(executableURL: URL(fileURLWithPath: "/bin/sh"), argumentsPrefix: ["-c", nextFrame + script, file.path])
}

/// A Tiny client over `child`, with the fixture asset and tokenizer under `root`.
func tinyClient(over child: MootAIChild, root: URL, prefillTokens: Int = 1024,
                        requestTimeoutSeconds: UInt64 = 5, requestTimeout: TimeInterval? = nil) throws -> CoreAINuExtractFactExtractor {
    let asset = root.appendingPathComponent("test.aimodel")
    try FileManager.default.createDirectory(at: asset, withIntermediateDirectories: true)
    let tokenizer = root.appendingPathComponent("tokenizer.json")
    try Data("{}".utf8).write(to: tokenizer)
    return try CoreAINuExtractFactExtractor(child: child, assetURL: asset, tokenizerURL: tokenizer, modelVersion: "test",
        prefillTokens: prefillTokens, requestTimeout: requestTimeout ?? TimeInterval(requestTimeoutSeconds))
}

/// Writes `responses` to `root/name`, for a scripted child to `cat`.
func answerFile(_ responses: [MootAIProtocol.Response], in root: URL, _ name: String) throws -> URL {
    let url = root.appendingPathComponent(name)
    FileManager.default.createFile(atPath: url.path, contents: nil)
    let handle = try FileHandle(forWritingTo: url)
    for response in responses { try MootAIProtocol.write(response, to: handle) }
    try handle.close()
    return url
}

func tinyScratch() throws -> URL {
    let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
    try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
    return root
}

extension CoreAINuExtractFactExtractor {
    /// Occupies this actor's executor until `gate` is signalled: resumes
    /// `entered` once the actor is running this method, then blocks. Synchronous,
    /// so the actor cannot be re-entered at a suspension point while it is held.
    func holdExecutor(entered: CheckedContinuation<Void, Never>, gate: DispatchSemaphore) {
        entered.resume()
        gate.wait()
    }
}

/// The gate a held extractor waits on. It opens once, and remembers who opened
/// it first: the test after its sample returned, or the ceiling.
final class ExecutorGate: @unchecked Sendable {
    let semaphore = DispatchSemaphore(value: 0)
    private let lock = NSLock()
    private var openedBy: String?
    /// Opens the gate if it is still shut and returns who opened it first.
    func open(by opener: String) -> String {
        lock.withLock {
            if openedBy == nil { openedBy = opener; semaphore.signal() }
            return openedBy ?? opener
        }
    }
}

/// Reports a killed child as still running until released, so its reap cannot
/// finish: no real child survives SIGKILL, so this is how a test holds one open.
final class HeldKill: @unchecked Sendable {
    private let lock = NSLock()
    private var engaged = true
    func observe(_ process: Process) -> Bool { lock.withLock { engaged } || process.isRunning }
    func release() { lock.withLock { engaged = false } }
}
#endif
