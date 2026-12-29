#if os(macOS)
import Darwin
import Foundation
import Synchronization
import Testing
@testable import ModelRuntimeKit

private typealias W = MootAIProtocol

/// Reads one frame from stdin (its 4-byte big-endian length, then its body);
/// exits quietly at end of file.
private let next = #"next() { set -- $(/bin/dd bs=1 count=4 2>/dev/null | /usr/bin/od -An -tu1); "#
    + #"[ $# -eq 4 ] || exit 0; /bin/dd bs=1 count=$(( ($1 << 24) | ($2 << 16) | ($3 << 8) | $4 )) of=/dev/null 2>/dev/null; }; "#

/// The classifier worker's golden descriptor, the same text as the unit tests'
/// `ClassifierWireGolden.descriptor`, which this integration target cannot see.
private let goldenDescriptor = #"{"packageID":"p","checkpointRevision":"r","assets":[{"name":"member_manifest.json","path":"/m/member_manifest.json","sha256":"0000000000000000000000000000000000000000000000000000000000000000","bytes":2}],"tokenizerHash":"","architecture":"arctic-finder-member-coreai","precision":"fp16","backendABI":"arctic-finder-member-v1","adapterVersion":"kgf-finders-selected-tiny-v2","supportedTaskKinds":["classification"],"languages":["en"],"inputLimit":65536,"outputLimit":0,"installedBytes":2,"estimatedPeakBytes":100}"#

/// The helpers every mootai child suite uses.
protocol MootAIChildFixtures: Sendable {}

extension MootAIChildFixtures {
    /// A scratch directory for one test's frame files.
    func scratch() throws -> URL {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("mootai-child-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        return root
    }

    /// Writes `frames` to `root/name`, for a scripted child to `cat`.
    func frames(_ frames: [MootAIProtocol.Response], in root: URL, _ name: String) throws {
        let url = root.appendingPathComponent(name)
        FileManager.default.createFile(atPath: url.path, contents: nil)
        let handle = try FileHandle(forWritingTo: url)
        for frame in frames { try W.write(frame, to: handle) }
        try handle.close()
    }

    /// A child of `/bin/sh` running `script` (after the `next` helper) with the
    /// fixture directory as `$0`.
    func child(_ script: String, in root: URL, limits: MootAIChildLimits = .standard,
               uptime: (@Sendable () -> TimeInterval)? = nil,
               onChildDeath: (@Sendable (ModelPackageDescriptor) -> Void)? = nil) throws -> MootAIChild {
        try MootAIChild(executableURL: URL(fileURLWithPath: "/bin/sh"), argumentsPrefix: ["-c", next + script, root.path],
                        limits: limits, uptime: uptime ?? { ProcessInfo.processInfo.systemUptime }, onChildDeath: onChildDeath)
    }

    func descriptor(_ packageID: String) throws -> ModelPackageDescriptor {
        let golden = try JSONDecoder().decode(ModelPackageDescriptor.self, from: Data(goldenDescriptor.utf8))
        return ModelPackageDescriptor(packageID: packageID, checkpointRevision: golden.checkpointRevision,
            assets: golden.assets, tokenizerHash: golden.tokenizerHash, architecture: golden.architecture,
            precision: golden.precision, backendABI: golden.backendABI, adapterVersion: golden.adapterVersion,
            supportedTaskKinds: golden.supportedTaskKinds, languages: golden.languages, inputLimit: golden.inputLimit,
            outputLimit: golden.outputLimit, installedBytes: golden.installedBytes,
            estimatedPeakBytes: golden.estimatedPeakBytes)
    }

    func request(_ label: String = "a") -> ClassificationRequest {
        ClassificationRequest(requestID: UUID(), text: "Ada wrote", labels: [RuntimeLabel(id: label, text: "A")],
                              multiLabel: true, taskRecipe: "r", limit: 1, deadline: Date().addingTimeInterval(20))
    }

    func classified(_ requestID: UInt64, _ value: Double = 0.25) -> MootAIProtocol.Response {
        var response = W.Response(protocolVersion: W.version, requestID: requestID, result: nil, rawOutput: nil, error: nil)
        response.classification = .init(scores: [.init(labelID: "a", value: value)], coveredLabels: 1, truncated: false)
        return response
    }

    func ack(_ requestID: UInt64, _ packageID: String = "p") -> MootAIProtocol.Response {
        W.Response.acknowledgement(requestID: requestID, packageID: packageID)
    }

    /// Whether `url` exists within `seconds`, checked every 10 ms: a wait on a file a scripted child creates.
    func appears(_ url: URL, within seconds: TimeInterval) async -> Bool {
        let deadline = ContinuousClock.now.advanced(by: .milliseconds(Int(seconds * 1000)))
        while !FileManager.default.fileExists(atPath: url.path) {
            guard ContinuousClock.now < deadline else { return false }
            try? await Task.sleep(for: .milliseconds(10))
        }
        return true
    }

    /// Wait for a classification to enter the real backend before it hops to the
    /// child actor, which can be held by a stop throughout this observation.
    func classificationArrives(at child: MootAIModelChild, after count: UInt64, within seconds: TimeInterval) async -> Bool {
        let deadline = ContinuousClock.now.advanced(by: .seconds(seconds))
        while child.classificationRequestsArrived() == count {
            guard ContinuousClock.now < deadline else { return false }
            do { try await Task.sleep(for: .milliseconds(10)) } catch { return false }
        }
        return true
    }

    /// Observe a pid's kernel birth identity for assertions about this test's already
    /// started child; unlike a pid-only liveness test this does not mistake reuse for survival.
    func processIdentity(_ pid: pid_t) -> MootAIMemoryProbe.Identity? {
        var info = proc_taskallinfo()
        guard pid > 0, let size = Int32(exactly: MemoryLayout<proc_taskallinfo>.size),
              proc_pidinfo(pid, PROC_PIDTASKALLINFO, 0, &info, size) == size,
              info.pbsd.pbi_pid == UInt32(bitPattern: pid),
              info.pbsd.pbi_ppid == UInt32(bitPattern: getpid()) else { return nil }
        return .init(pid: pid, startSeconds: info.pbsd.pbi_start_tvsec, startMicroseconds: info.pbsd.pbi_start_tvusec)
    }

    func releasingHeldChild<Result: Sendable>(_ child: MootAIChild, release: URL,
                                              _ body: () async throws -> Result) async rethrows -> Result {
        do {
            let result = try await body()
            FileManager.default.createFile(atPath: release.path, contents: nil)
            await child.modelChild("p")?.unload(packageID: "p")
            return result
        } catch {
            FileManager.default.createFile(atPath: release.path, contents: nil)
            await child.modelChild("p")?.unload(packageID: "p")
            throw error
        }
    }

    /// The `start.<pid>` files the scripted children have written in `root`, by name.
    func startFiles(in root: URL) throws -> [String] {
        try FileManager.default.contentsOfDirectory(atPath: root.path).filter { $0.hasPrefix("start.") }.sorted()
    }

    /// Whether this birth identity is gone (reaped or its pid reused) within the
    /// deadline. Zombies retain their identity until collection and do not count as gone.
    func gone(_ identity: MootAIMemoryProbe.Identity, within seconds: TimeInterval) async -> Bool {
        let deadline = ContinuousClock.now.advanced(by: .seconds(seconds))
        while processIdentity(identity.pid) == identity {
            guard ContinuousClock.now < deadline else { return false }
            try? await Task.sleep(for: .milliseconds(10))
        }
        return true
    }

    /// A `/bin/sleep` with this launch's own pipes, retained for identity authentication.
    /// Call `stop` in a defer to kill and reap it even when a requirement throws.
    /// The reap after a kill is given `graceSeconds` (a killed `sleep` is reaped in
    /// milliseconds, so the 2 s is only a ceiling): a 0 s budget would give up before
    /// the reap and `stop` would return a child still unreaped.
    func startSleeper() throws -> MootAIProcess {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/bin/sleep")
        process.arguments = ["30"]
        return try MootAIProcess.launch(process, graceSeconds: 2)
    }

    /// Runs `body` against a child that ignores the end of its stdin, with a graceful
    /// period and a reap deadline of 0.3 s each, and whose reaps `ReapHold` holds from
    /// before its first stop. `p` is loaded when `body` starts. In every exit path, a
    /// failed requirement included, the hold is released, the child is released and
    /// `p` is unloaded before the scratch directory goes.
    ///
    /// A later child (started only when a start is not refused) answers its load and
    /// one classification, then waits on its stdin, so a test whose start is not
    /// refused gets answers instead of a stall.
    func withHeldReap(limits: MootAIChildLimits = MootAIChildLimits(idleSeconds: 30),
                      timing: ChildPhaseTiming? = nil, recordRelaunchPhases: Bool = false,
                      _ body: (HeldReap) async throws -> Void) async throws {
        let root = try scratch()
        defer { try? FileManager.default.removeItem(at: root) }
        try frames([ack(1)], in: root, "ack.bin")
        try frames([ack(2)], in: root, "ack2.bin")
        try frames([classified(3)], in: root, "answer3.bin")
        let release = root.appendingPathComponent("release")
        // The first child records its pid, answers the load, then ignores the end of
        // its stdin until `release` exists: only the parent's SIGKILL ends it.
        // Opt-in child-side evidence leaves the other held-reap scripts byte-identical.
        let shellStarted = recordRelaunchPhases ? #"/usr/bin/touch "$0/started.$$"; "# : ""
        let firstOutput = recordRelaunchPhases ? #"/usr/bin/touch "$0/output.$$"; "# : ""
        let mootai = try child(shellStarted + #"if [ -e "$0/pid" ]; then next; "#
            + firstOutput + #"/bin/cat "$0/ack2.bin"; next; /bin/cat "$0/answer3.bin"; /bin/cat > /dev/null; exit 0; fi; "#
            + #"echo $$ > "$0/pid"; next; "# + firstOutput
            + #"/bin/cat "$0/ack.bin"; /bin/cat > /dev/null; while [ ! -e "$0/release" ]; do /bin/sleep 0.02; done"#,
            in: root, limits: limits)
        let hold = ReapHold()
        let model = mootai.modelChild(creating: "p")
        await model.setGracefulExitSeconds(0.3)
        await model.setReapObservation { hold.observe($0) }
        do {
            timing?.mark("fixture-backend-call")
            let backend = try await mootai.backend(descriptor: try descriptor("p"), judgeTemplateSHA256: nil)
            timing?.mark("fixture-backend-return")
            let text = try String(contentsOf: root.appendingPathComponent("pid"), encoding: .utf8)
            let pid = try #require(Int32(text.trimmingCharacters(in: .whitespacesAndNewlines)))
            timing?.mark("held-reap-body-entry")
            try await body(HeldReap(child: mootai, model: model, hold: hold, backend: backend, pid: pid, root: root))
            timing?.mark("held-reap-body-return")
        } catch {
            timing?.mark("failure-cleanup-call")
            await releaseHeldReap(model, hold: hold, release: release)
            timing?.mark("failure-cleanup-return")
            throw error
        }
        timing?.mark("cleanup-call")
        await releaseHeldReap(model, hold: hold, release: release)
        timing?.mark("cleanup-return")
    }

    func releaseHeldReap(_ model: MootAIModelChild, hold: ReapHold, release: URL) async {
        hold.release()
        FileManager.default.createFile(atPath: release.path, contents: nil)
        await model.host(MootAIHosting())
        await model.unload(packageID: "p")
    }

    /// The pid of a pending previous child, waiting up to `seconds` for one to appear (checked every 10 ms).
    func unreapedWithin(_ child: MootAIModelChild, seconds: TimeInterval) async -> pid_t? {
        let deadline = ContinuousClock.now.advanced(by: .milliseconds(Int(seconds * 1000)))
        while true {
            if let pid = await child.unreapedProcessID() { return pid }
            guard ContinuousClock.now < deadline else { return nil }
            try? await Task.sleep(for: .milliseconds(10))
        }
    }

    /// Whether no previous child is pending within `seconds` (checked every 10 ms).
    func pendingClears(_ child: MootAIModelChild, within seconds: TimeInterval) async -> Bool {
        let deadline = ContinuousClock.now.advanced(by: .milliseconds(Int(seconds * 1000)))
        while await child.unreapedProcessID() != nil {
            guard ContinuousClock.now < deadline else { return false }
            try? await Task.sleep(for: .milliseconds(10))
        }
        return true
    }

    /// One pipe descriptor record of `pid`'s descriptor `fd`; nil when it is not
    /// an open pipe this process can read.
    func pipeRecord(_ pid: pid_t, _ fd: Int32) -> pipe_fdinfo? {
        var info = pipe_fdinfo()
        let size = Int32(MemoryLayout<pipe_fdinfo>.size)
        return proc_pidfdinfo(pid, fd, PROC_PIDFDPIPEINFO, &info, size) == size ? info : nil
    }

    /// `PIPE_EOF` (sys/pipe.h): set on a pipe end once its peer has closed.
    var pipeEOF: Int32 { 0x080 }
}

/// The packages a death hook was called with.
final class DeathLog: @unchecked Sendable {
    private let lock = NSLock()
    private var ids: [String] = []
    var all: [String] { lock.withLock { ids } }
    func add(_ descriptor: ModelPackageDescriptor) { lock.withLock { ids.append(descriptor.packageID) } }
}

/// Seconds on a test clock standing in for system uptime.
final class UptimeClock: @unchecked Sendable {
    private let lock = NSLock()
    private var current: TimeInterval = 1_000
    var now: TimeInterval { lock.withLock { current } }
    func advance(_ seconds: TimeInterval) { lock.withLock { current += seconds } }
}

/// How many times a test's watchdog has released a child, counted under a lock.
final class ReleaseCount: @unchecked Sendable {
    private let lock = NSLock()
    private var made = 0
    var count: Int { lock.withLock { made } }
    /// Record one watchdog release before publishing its release file.
    func record() { lock.withLock { made += 1 } }
}

/// The reap observation of a held reap: it reports the killed child as still
/// running while the hold is engaged, so the reap cannot finish. No real child
/// survives SIGKILL, so this seam is the only way a test reaches a reap in
/// progress. It counts its consultations, so a test can tell the reap was reached.
final class ReapHold: @unchecked Sendable {
    private let lock = NSLock()
    private var engaged = true
    private var consultations = 0
    private var nextObservation: (@Sendable () -> Void)?
    private var observedProcess: Process?

    /// How many times the reap observation has been consulted.
    var observed: Int { lock.withLock { consultations } }

    /// The process the observation was last consulted about: the held child, so a
    /// test can wait for Foundation to report it ended before it releases the hold.
    var lastProcess: Process? { lock.withLock { observedProcess } }

    /// Run a one-shot rendezvous inside the next reap observation, outside the lock.
    func onNextObservation(_ action: @escaping @Sendable () -> Void) {
        lock.withLock { nextObservation = action }
    }

    /// Count one consultation and answer whether the process still counts as running.
    func observe(_ process: Process) -> Bool {
        let (held, action) = lock.withLock {
            consultations += 1
            observedProcess = process
            let action = nextObservation
            nextObservation = nil
            return (engaged, action)
        }
        action?()
        return held || process.isRunning
    }

    /// Stop holding: the reap sees the process's real state from now on.
    func release() { lock.withLock { engaged = false } }
}

/// A child stopped inside a held reap, with what the held-reap tests need.
struct HeldReap {
    let child: MootAIChild
    let model: MootAIModelChild
    /// The reap observation that holds the stopping child.
    let hold: ReapHold
    /// `p`'s backend in the child, made before the stop.
    let backend: MootAIBackend
    /// The pid of the child the test stops.
    let pid: pid_t
    /// The fixture directory: a test that spends request ids before its later
    /// start rewrites `ack2.bin` for the id that start's load will carry.
    let root: URL
}

/// A kernel watch on the exit of `pid`, a direct child of this process, that
/// carries its wait status (`NOTE_EXITSTATUS`), so a test can say how the child
/// ended without reaping it: Foundation's `Process` still reaps it.
final class ChildEnding {
    private let queue: Int32

    /// Register the watch; nil when the kernel refuses it. Register before the
    /// child can end: an exit before registration is not reported.
    init?(pid: pid_t) {
        let queue = kqueue()
        guard queue >= 0 else { return nil }
        var change = kevent(ident: UInt(pid), filter: Int16(EVFILT_PROC), flags: UInt16(EV_ADD | EV_ENABLE | EV_ONESHOT),
                            fflags: UInt32(NOTE_EXIT) | UInt32(bitPattern: NOTE_EXITSTATUS), data: 0, udata: nil)
        guard kevent(queue, &change, 1, nil, 0, nil) == 0 else { close(queue); return nil }
        self.queue = queue
    }

    /// How the child ended (`signal=<n>` or `exit=<n>`), waiting up to 100 ms
    /// for the event; `unknown` when it has not arrived.
    func reason() -> String {
        var event = kevent()
        var wait = timespec(tv_sec: 0, tv_nsec: 100_000_000)
        guard kevent(queue, nil, 0, &event, 1, &wait) == 1 else { return "unknown" }
        let status = Int32(truncatingIfNeeded: event.data)
        let signal = status & 0x7f
        return signal != 0 && signal != 0x7f ? "signal=\(signal)" : "exit=\((status >> 8) & 0xff)"
    }

    deinit { close(queue) }
}

/// Test-side elapsed checkpoints for S-358 evidence. Backend-call intervals include
/// process startup, frame handling and scheduling; they do not isolate launch or reap.
/// The relaunch-shell-started and relaunch-first-output marks use file mtimes (wall
/// clock, filesystem precision): observations of the child's own startup and output,
/// not the parent's exact spawn-return instant (S-368).
final class ChildPhaseTiming: Sendable {
    private let started = ContinuousClock.now
    private let startDate = Date()
    private let phases = Mutex<[(String, TimeInterval)]>([])

    /// Record a checkpoint as elapsed time from test entry, including across tasks.
    func mark(_ phase: String) { mark(phase, at: .now) }

    /// Record a checkpoint at `instant`, captured earlier on the monotonic clock
    /// (an event's own time rather than when the test read it), as elapsed time from test entry.
    func mark(_ phase: String, at instant: ContinuousClock.Instant) {
        let components = started.duration(to: instant).components
        let elapsed = Double(components.seconds) + Double(components.attoseconds) / 1e18
        phases.withLock { $0.append((phase, elapsed)) }
    }

    /// Record a child-side wall-clock observation retrospectively from test entry.
    func record(_ phase: String, at date: Date) {
        phases.withLock { $0.append((phase, date.timeIntervalSince(startDate))) }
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

// MARK: - Runtime-manager proxy fixtures (MootAIBackendRefusalDropTests.swift)

/// Real asset and a valid identity for the manager's pre- and post-load checks.
func proxyDescriptor(in root: URL) throws -> ModelPackageDescriptor {
    let assetURL = root.appendingPathComponent("weights.bin")
    try Data("abc".utf8).write(to: assetURL)
    let asset = ModelAsset(name: "weights.bin", path: assetURL.path,
        sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad", bytes: 3)
    let provisional = ModelPackageDescriptor(packageID: "", checkpointRevision: "r", assets: [asset],
        tokenizerHash: "", architecture: "fixture-classifier", precision: "fp32", backendABI: "test-v1",
        adapterVersion: "1", supportedTaskKinds: ["classification", "structured-generation"], languages: ["en"],
        inputLimit: 4096, outputLimit: 64, installedBytes: 3, estimatedPeakBytes: 100)
    return ModelPackageDescriptor(packageID: try provisional.derivedPackageID(), checkpointRevision: "r", assets: [asset],
        tokenizerHash: "", architecture: "fixture-classifier", precision: "fp32", backendABI: "test-v1",
        adapterVersion: "1", supportedTaskKinds: ["classification", "structured-generation"], languages: ["en"],
        inputLimit: 4096, outputLimit: 64, installedBytes: 3, estimatedPeakBytes: 100)
}

/// Counts loads and unloads while forwarding every operation to the real child backend.
actor ProxyFactory: ModelRuntimeBackendFactory {
    let child: MootAIChild
    private var loads = 0
    private var unloads = 0
    init(child: MootAIChild) { self.child = child }
    func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        loads += 1
        return CountedProxy(backend: try await child.backend(descriptor: descriptor, judgeTemplateSHA256: nil), counter: self)
    }
    func recordUnload() { unloads += 1 }
    func loadCount() -> Int { loads }
    func unloadCount() -> Int { unloads }
}

private struct CountedProxy: ModelRuntimeBackend {
    let backend: MootAIBackend
    let counter: ProxyFactory
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification { try await backend.classify(request) }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration { try await backend.generate(request) }
    func cancel(requestID: UUID) async { await backend.cancel(requestID: requestID) }
    func observedMemory(now: Date) async -> RuntimeMemorySample { await backend.observedMemory(now: now) }
    func unload() async { await counter.recordUnload(); await backend.unload() }
}

func proxyReservation(_ packageID: String) -> RuntimeReserveRequest {
    RuntimeReserveRequest(ownerID: "proxy-test", packageID: packageID, priority: .foreground,
        requestBytes: 0, deadline: Date(timeIntervalSinceNow: 60))
}
#endif
