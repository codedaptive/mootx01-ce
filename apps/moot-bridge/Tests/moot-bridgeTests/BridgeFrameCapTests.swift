import Darwin
import Foundation
import Synchronization
import Testing
@testable import moot_bridge

// BridgeFrameCapTests.swift — the frame cap on both sides of the bridge (SPEC § 5 B-13).
// The ten cases each have a same-named snake_case twin in
// rust/tests/frame_cap.rs. The regular-file case (regularFileClientFrameIsRefused...) checks
// refusal and recovery with a file as stdin. The bridge's memory on a 64 MiB regular-file frame
// is measured in Tests/Validation/moot-bridgeValidationTests/RegularFileFrameRSSValidationTests.swift.
//
// The cap counts the bytes of a line before its `\n`, and a `\r` before that `\n` counts too.
// The `\n` does not. A line of exactly the cap is accepted. One byte more is over the cap.
//
//   - A client frame over 4 MiB is refused with -32700 and id null. No backend sees it, and
//     the session goes on.
//   - A backend reply over 16 MiB is a typed error. A relayed request gets -32603 with its id.
//     A mirrored write counts one secondary failure. A reply to initialize fails the start.
//
// The pipe-based sessions drive a live BridgeServer: client input is written from a
// background thread while `run` executes, and output drains on another thread at the same
// time. Writing all input before `run` or draining only afterwards would deadlock on the
// roughly 64 KiB pipe buffer. The regular-file case launches the built bridge directly with
// file-backed stdin, stdout and stderr. Session and teardown watchdogs bound the main waits.
//
// The stubs are `/usr/bin/awk` scripts. They log each frame's byte length and never its
// content, so a 4 MiB frame costs no more to check than a small one. The big replies are padded
// by a child `head | tr` process, so awk never builds a 16 MiB string.

// Serialized because the tests share the machine's CPU and memory, not state. Nine of the ten
// push 4-16 MiB through the debug-build bridge's line scan, and the relayed replies through its
// JSON parse too. Run in parallel, they starve each other
// and the rest of the target: a full test run of 2026-11-05 22:46 took 62.6 s in tests, with
// unrelated tests at 5.9 s, against 44.7 s serialized.
@Suite("Frame cap: client frames and backend replies", .serialized)
struct BridgeFrameCapTests {

    // MARK: - Stub program

    /// The stub backend, as an awk program. It counts the frames it receives, logs each frame's
    /// byte length, and answers every frame that has an id. Its environment:
    ///
    ///   - `MOOT_CAP_LOG`: the file that receives one line per frame received, its byte length.
    ///   - `MOOT_CAP_BIG_FRAME`: the frame number (the handshake is frame 1) answered with the big
    ///     reply. 0 means none.
    ///   - `MOOT_CAP_BIG_LENGTH`: the byte length of that big reply, before its newline.
    ///
    /// A reply copies the request's id token as the client wrote it, so a string id and a numeric
    /// id both come back unchanged. `log` is an awk builtin, so the log path is `log_path`.
    /// `fflush()` runs after every reply: the bridge waits for the reply line, and awk would
    /// otherwise hold it in its buffer.
    private static let stubProgram = #"""
    # frame-cap-stub.awk: the stub backend for BridgeFrameCapTests.swift.
    # A frame with no "id" is a notification, and gets no reply.

    function raw_id(line,    at, rest, end) {
        at = index(line, "\"id\":")
        if (at == 0) return ""
        rest = substr(line, at + 5)
        if (substr(rest, 1, 1) == "\"") {
            end = index(substr(rest, 2), "\"")
            return substr(rest, 1, end + 1)
        }
        match(rest, /^-?[0-9]+/)
        return substr(rest, 1, RLENGTH)
    }

    function small_reply(token) {
        printf "{\"jsonrpc\":\"2.0\",\"id\":%s,\"result\":{\"content\":[{\"type\":\"text\",\"text\":\"filed memory 123e4567-e89b-12d3-a456-426614174000\"}],\"protocolVersion\":\"2024-11-05\",\"capabilities\":{},\"serverInfo\":{\"name\":\"stub\",\"version\":\"0\"}}}\n", token
        fflush()
    }

    # The big reply has the same shape, with its text padded so the whole line is big_len bytes.
    # The pad comes from a child process (head | tr), so awk never builds a 16 MiB string.
    function big_reply(token,    prefix, suffix, pad) {
        prefix = "{\"jsonrpc\":\"2.0\",\"id\":" token ",\"result\":{\"content\":[{\"type\":\"text\",\"text\":\"filed memory 123e4567-e89b-12d3-a456-426614174000 "
        suffix = "\"}],\"protocolVersion\":\"2024-11-05\",\"capabilities\":{},\"serverInfo\":{\"name\":\"stub\",\"version\":\"0\"}}}"
        pad = big_len - length(prefix) - length(suffix)
        printf "%s", prefix
        fflush()
        system("head -c " pad " /dev/zero | tr '\\000' a")
        printf "%s\n", suffix
        fflush()
    }

    BEGIN {
        log_path = ENVIRON["MOOT_CAP_LOG"]
        big_frame = ENVIRON["MOOT_CAP_BIG_FRAME"] + 0
        big_len = ENVIRON["MOOT_CAP_BIG_LENGTH"] + 0
        frames = 0
    }

    {
        frames++
        printf "%d\n", length($0) >> log_path
        close(log_path)
        token = raw_id($0)
        if (token == "") next
        if (big_frame > 0 && frames == big_frame) {
            big_reply(token)
        } else {
            small_reply(token)
        }
    }
    """#

    // MARK: - Configuration

    /// The primary's verb map: writes are `moot_file_memory`, reads are `moot_recall`.
    private static let primaryVerbMap = VerbMap(
        write: "moot_file_memory",
        query: "moot_recall",
        constantArgs: ["location": "mirror"],
        resultFormat: .mootText)

    /// The secondary's verb map. Its mirrored write is `mempalace_add_drawer`, and its
    /// confirmation is mootText, so a reply that carries `filed memory <UUID>` confirms a write.
    private static let secondaryVerbMap = VerbMap(
        write: "mempalace_add_drawer",
        query: "mempalace_search",
        constantArgs: ["wing": "bridge", "room": "mirror"],
        resultFormat: .mootText)

    /// How long a session may run before the watchdog stops its backends and the test fails with
    /// a timeout. This is a hang guard, not a speed target. A session still running at this point
    /// is treated as hung, and the test fails on the timeout, not on an assertion about the bridge.
    /// It bounds a whole start or session, so it is set well above the per-wait `childHangBound`.
    private static let runTimeout: Duration = .seconds(180)

    /// A teardown hang bound, not a speed target, for a bridge, writer or reader to finish
    /// once its transports are closed: the shared per-wait `childHangBound`.
    private static let stopGrace: Duration = childHangBound

    // MARK: - Frames and replies

    /// The fixed `id` of a reply to a write, as the stub copies it. The uuid is the one the
    /// mootText confirmation parses.
    private static let uuid = "123e4567-e89b-12d3-a456-426614174000"

    /// The tail every stub reply shares. It is also a valid initialize result, so the same reply
    /// can answer the handshake.
    private static let replyTail =
        "\"}],\"protocolVersion\":\"2024-11-05\",\"capabilities\":{},\"serverInfo\":{\"name\":\"stub\",\"version\":\"0\"}}}"

    /// A JSON string literal for a plain id, quotes included, as it appears on the wire.
    private static func jsonString(_ text: String) -> String { "\"\(text)\"" }

    /// The reply head, up to the end of the confirmation text. The raw id is copied as written.
    private static func replyHead(_ rawID: String) -> String {
        "{\"jsonrpc\":\"2.0\",\"id\":\(rawID),\"result\":{\"content\":[{\"type\":\"text\",\"text\":\"filed memory \(uuid)"
    }

    /// The reply the stub gives to a frame that is not the big one, as the exact bytes of its
    /// line, without the newline.
    private static func smallReply(rawID: String) -> [UInt8] {
        Array((replyHead(rawID) + replyTail).utf8)
    }

    /// The big reply: the same shape, with its confirmation text padded with `a` so the whole
    /// line is exactly `totalLength` bytes before its newline.
    private static func bigReply(rawID: String, totalLength: Int) -> [UInt8] {
        let head = Array((replyHead(rawID) + " ").utf8)
        let tail = Array(replyTail.utf8)
        return head + [UInt8](repeating: 0x61, count: totalLength - head.count - tail.count) + tail
    }

    /// A `tools/call` of the primary's query tool, padded inside its query string so the frame is
    /// exactly `totalLength` bytes before its newline.
    private static func queryFrame(id: String, totalLength: Int) -> [UInt8] {
        let head = Array("{\"jsonrpc\":\"2.0\",\"id\":\(jsonString(id)),\"method\":\"tools/call\",\"params\":{\"name\":\"moot_recall\",\"arguments\":{\"query\":\"".utf8)
        let tail = Array("\"}}}".utf8)
        return head + [UInt8](repeating: 0x78, count: totalLength - head.count - tail.count) + tail
    }

    /// A small `tools/call` of the primary's query tool.
    private static func smallRequest(id: String) -> [UInt8] {
        Array("{\"jsonrpc\":\"2.0\",\"id\":\(jsonString(id)),\"method\":\"tools/call\",\"params\":{\"name\":\"moot_recall\",\"arguments\":{\"query\":\"again\"}}}".utf8)
    }

    /// A `tools/call` of the primary's write tool. The bridge mirrors it to the secondary.
    private static func writeRequest(id: String) -> [UInt8] {
        Array("{\"jsonrpc\":\"2.0\",\"id\":\(jsonString(id)),\"method\":\"tools/call\",\"params\":{\"name\":\"moot_file_memory\",\"arguments\":{\"content\":\"remember this\"}}}".utf8)
    }

    // MARK: - Line inspection

    /// The top-level object of a line small enough to parse. Lines of 4 KiB and more are not
    /// parsed. A 16 MiB line would cost seconds to parse, and the tests that receive one fail on
    /// its size first.
    private static func object(_ line: [UInt8]) -> [String: Any]? {
        guard line.count < 4_096 else { return nil }
        return (try? JSONSerialization.jsonObject(with: Data(line))) as? [String: Any]
    }

    /// A short description of a line for an assertion message. It never includes the whole
    /// line: a 16 MiB line in a message would bury the report.
    private static func describe(_ line: [UInt8]?) -> String {
        guard let line else { return "no line" }
        let head = String(decoding: line.prefix(80), as: UTF8.self)
        return "\(line.count) bytes, starting \(head)"
    }

    /// Splits the client output into its lines, without the newline. A final line with no
    /// newline is kept, so a truncated reply still shows up.
    private static func splitLines(_ bytes: [UInt8]) -> [[UInt8]] {
        bytes.withUnsafeBufferPointer { buffer in
            guard let base = buffer.baseAddress else { return [] }
            var lines: [[UInt8]] = []
            var start = 0
            while start < buffer.count {
                let end = memchr(base.advanced(by: start), 0x0A, buffer.count - start)
                    .map { UnsafeRawPointer(base).distance(to: UnsafeRawPointer($0)) } ?? buffer.count
                lines.append(Array(bytes[start..<end]))
                start = end + 1
            }
            return lines
        }
    }

    /// Compares complete reply bytes in bulk so debug builds do not walk 16 MiB element by element.
    private static func bytesEqual(_ lhs: [UInt8], _ rhs: [UInt8]) -> Bool {
        guard lhs.count == rhs.count else { return false }
        if lhs.isEmpty { return true }
        return lhs.withUnsafeBufferPointer { left in
            rhs.withUnsafeBufferPointer { right in
                guard let leftBase = left.baseAddress, let rightBase = right.baseAddress else { return false }
                return memcmp(leftBase, rightBase, left.count) == 0
            }
        }
    }

    /// The byte length of each frame a stub logged, in order. The log holds one length per line.
    private static func frameLengths(_ log: URL) -> [Int] {
        guard let text = try? String(contentsOf: log, encoding: .utf8) else { return [] }
        return text.split(separator: "\n").compactMap { Int($0) }
    }

    // MARK: - Session rig

    /// The launch command for one stub: its log path and its big-reply settings as env-var
    /// prefixes, then `awk -f <script>`. Paths are double-quoted, as the mirror tests quote them.
    private static func stubCommand(_ spec: CapStubSpec, log: URL, script: URL) -> String {
        "MOOT_CAP_LOG=\"\(log.path)\" MOOT_CAP_BIG_FRAME=\(spec.bigFrame) MOOT_CAP_BIG_LENGTH=\(spec.bigLength) /usr/bin/awk -f \"\(script.path)\""
    }

    private static func makeScratchDirectory() throws -> URL {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("moot-cap-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        return directory
    }

    private static func writeStubProgram(into directory: URL) throws -> URL {
        let script = directory.appendingPathComponent("frame-cap-stub.awk")
        try stubProgram.write(to: script, atomically: false, encoding: .utf8)
        return script
    }

    /// Runs `startBackend` with a watchdog. A start that does not return fails the test with
    /// its name, instead of holding the suite.
    private static func startWithin(_ config: BackendConfig) async throws -> BridgeBackend {
        let task = Task.detached { () -> Result<BridgeBackend, any Error> in
            do {
                return .success(try await startBackend(config))
            } catch {
                return .failure(error)
            }
        }
        guard let result = await awaitValue(task, within: runTimeout) else {
            throw CapHarnessFailure(description: "startBackend for \(config.name) did not return within \(runTimeout)")
        }
        return try result.get()
    }

    /// Starts both backends. When the second fails, the first is stopped before the error is
    /// thrown, so no stub is left running.
    private static func startPair(_ first: BackendConfig, _ second: BackendConfig) async throws -> (BridgeBackend, BridgeBackend) {
        let started = try await startWithin(first)
        do {
            return (started, try await startWithin(second))
        } catch {
            await started.transport.stop()
            throw error
        }
    }

    /// Creates a pipe with both ends close-on-exec. A backend started later does not inherit
    /// these ends, so a closed end reaches EOF when we close it.
    private static func makePipe() throws -> (read: Int32, write: Int32) {
        var fds: [Int32] = [-1, -1]
        guard pipe(&fds) == 0 else {
            throw CapHarnessFailure(description: "pipe() failed, errno \(errno)")
        }
        for fd in fds { _ = fcntl(fd, F_SETFD, FD_CLOEXEC) }
        return (fds[0], fds[1])
    }

    /// Writes all of `bytes` to `fd`, then closes it, which is the end of the client's input.
    /// Runs on its own thread, so the bridge can read while the writer is blocked on a full pipe.
    private static func feed(_ fd: Int32, _ bytes: [UInt8]) {
        defer { close(fd) }
        bytes.withUnsafeBytes { raw in
            var offset = 0
            while offset < raw.count {
                let written = write(fd, raw.baseAddress! + offset, raw.count - offset)
                if written < 0 {
                    if errno == EINTR { continue }
                    return
                }
                offset += written
            }
        }
    }

    /// Reads `fd` until end of stream into `sink`. Runs on its own thread, so the bridge never
    /// blocks on a full output pipe while the test is waiting for `run` to return.
    private static func drain(_ fd: Int32, into sink: CapByteSink) {
        var chunk = [UInt8](repeating: 0, count: 65_536)
        while true {
            let count = chunk.withUnsafeMutableBytes { read(fd, $0.baseAddress, $0.count) }
            if count < 0 && errno == EINTR { continue }
            if count <= 0 { return }
            sink.append(chunk[0..<count])
        }
    }

    /// Runs `work` on a dedicated thread and returns a task that completes with its result.
    private static func onThread<Value: Sendable>(_ work: @escaping @Sendable () -> Value) -> Task<Value, Never> {
        Task.detached {
            await withCheckedContinuation { (continuation: CheckedContinuation<Value, Never>) in
                Thread.detachNewThread { continuation.resume(returning: work()) }
            }
        }
    }

    /// Waits for `task` for at most `limit`. Returns its value, or nil when the limit passed
    /// first. The task is not cancelled on timeout, because a task blocked in a read does not
    /// honour cancellation. The caller stops the transports that block it.
    private static func awaitValue<Value: Sendable>(_ task: Task<Value, Never>, within limit: Duration) async -> Value? {
        await withCheckedContinuation { (continuation: CheckedContinuation<Value?, Never>) in
            let once = CapResumeOnce(continuation)
            Task.detached { once.resume(returning: await task.value) }
            Task.detached {
                try? await Task.sleep(for: limit)
                once.resume(returning: nil)
            }
        }
    }

    /// Runs one session against two stubs: the bridge is started, fed `frames` with each one's
    /// newline, and its client output is collected until `run` returns. Every backend is stopped
    /// before this returns, on every path.
    private static func runSession(primary: CapStubSpec, secondary: CapStubSpec, frames: [[UInt8]]) async throws -> CapSession {
        let scratch = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let script = try writeStubProgram(into: scratch)
        let primaryLog = scratch.appendingPathComponent("primary.log")
        let secondaryLog = scratch.appendingPathComponent("secondary.log")

        let (primaryBackend, secondaryBackend) = try await startPair(
            BackendConfig(name: primary.name,
                          command: stubCommand(primary, log: primaryLog, script: script),
                          verbMap: primaryVerbMap),
            BackendConfig(name: secondary.name,
                          command: stubCommand(secondary, log: secondaryLog, script: script),
                          verbMap: secondaryVerbMap))

        let stats = BridgeStats()
        let server = BridgeServer(backends: [primaryBackend, secondaryBackend], primaryIndex: 0,
                                  stats: stats, diagnostics: { _ in })

        let clientIn = try makePipe()
        let clientOut = try makePipe()
        // A write to a bridge that has stopped reading must fail with EPIPE, not raise SIGPIPE.
        _ = fcntl(clientIn.write, F_SETNOSIGPIPE, 1)

        let payload = frames.reduce(into: [UInt8]()) { buffer, frame in
            buffer.append(contentsOf: frame)
            buffer.append(0x0A)
        }
        let writer = onThread { feed(clientIn.write, payload) }
        let sink = CapByteSink()
        let reader = onThread { drain(clientOut.read, into: sink) }

        let box = CapServerBox(server: server)
        let inRead = clientIn.read
        let outWrite = clientOut.write
        let run = Task.detached { () -> String? in
            do {
                try await box.server.run(
                    clientIn: FileHandle(fileDescriptor: inRead, closeOnDealloc: false),
                    clientOut: FileHandle(fileDescriptor: outWrite, closeOnDealloc: false))
                return nil
            } catch {
                return "\(error)"
            }
        }

        // `first` is nil when the watchdog fired before `run` returned. Only this first wait says
        // whether the bridge finished on its own. The stop below makes `run` return with errors, so
        // a run that the watchdog ended must not be read as finished.
        let first = await awaitValue(run, within: runTimeout)
        let finished = first != nil
        var outcome = first
        if !finished {
            // The bridge hung. Stopping the backends ends their streams, so a bridge blocked on
            // a backend read returns with an error.
            await primaryBackend.transport.stop()
            await secondaryBackend.transport.stop()
            outcome = await awaitValue(run, within: stopGrace)
        }
        await primaryBackend.transport.stop()
        await secondaryBackend.transport.stop()
        let runError: String? = outcome.flatMap { $0 }

        // Once `run` has returned, nothing writes to clientOut. Our copy of its write end is
        // then the last one open, and closing it gives the reader end of stream. Closing the
        // read end of clientIn unblocks a writer that is still waiting on a full pipe.
        // A bridge that did not return may still hold these descriptors, so they stay open.
        var readerDone = false
        if finished {
            close(outWrite)
            close(inRead)
            _ = await awaitValue(writer, within: stopGrace)
            readerDone = await awaitValue(reader, within: stopGrace) != nil
            if readerDone { close(clientOut.read) }
        }

        let bytes = sink.snapshot()
        let secondaryFailures = await stats.snapshot().secondaryFailureCount
        return CapSession(
            clientLines: splitLines(bytes),
            finished: finished,
            runError: runError,
            primaryFrames: frameLengths(primaryLog),
            secondaryFrames: frameLengths(secondaryLog),
            secondaryFailures: secondaryFailures)
    }

    /// Records a failure when the session did not finish, or when `run` threw.
    private static func expectCleanRun(_ session: CapSession) {
        #expect(session.finished, "the bridge did not return within \(runTimeout): it hung")
        #expect(session.runError == nil, "the bridge's run threw: \(session.runError ?? "")")
    }

    // MARK: - Client frames

    @Test("The client and backend caps are named byte constants")
    func capsAreNamedConstants() {
        #expect(BridgeServer.clientFrameMaxBytes == 4 * 1024 * 1024)
        #expect(RawMCPBackend.backendReplyMaxBytes == 16 * 1024 * 1024)
    }

    /// A frame one byte under the client cap is forwarded to the primary, and its reply reaches
    /// the client unchanged.
    // slow: 4 MiB at the S-29 client cap, CPU-bound scan and parse in a debug build, no wait
    @Test("A client frame one byte under 4 MiB is forwarded, and the backend's reply reaches the client")
    func clientFrameOneByteUnderCapIsForwarded() async throws {
        let frame = Self.queryFrame(id: "big1", totalLength: 4_194_303)
        let session = try await Self.runSession(
            primary: CapStubSpec(name: "alpha", bigFrame: 0, bigLength: 0),
            secondary: CapStubSpec(name: "beta", bigFrame: 0, bigLength: 0),
            frames: [frame])
        Self.expectCleanRun(session)
        #expect(session.clientLines.count == 1, "expected one client line, got \(session.clientLines.count)")
        let reply = session.clientLines.first
        let relayed = reply == Self.smallReply(rawID: Self.jsonString("big1"))
        #expect(relayed, "the client did not get the backend's reply: \(Self.describe(reply))")
        #expect(session.primaryFrames.count == 2, "the primary should receive the handshake and the frame, got \(session.primaryFrames.count) frames")
        #expect(session.primaryFrames.last == 4_194_303, "the primary should receive the frame at 4194303 bytes, got \(String(describing: session.primaryFrames.last))")
    }

    /// A frame exactly at the client cap is forwarded. The cap counts bytes before the newline,
    /// and a frame of exactly the cap is accepted.
    // slow: 4 MiB at the S-29 client cap, CPU-bound scan and parse in a debug build, no wait
    @Test("A client frame exactly at 4 MiB is forwarded, and the backend's reply reaches the client")
    func clientFrameAtCapIsForwarded() async throws {
        let frame = Self.queryFrame(id: "big2", totalLength: 4_194_304)
        let session = try await Self.runSession(
            primary: CapStubSpec(name: "alpha", bigFrame: 0, bigLength: 0),
            secondary: CapStubSpec(name: "beta", bigFrame: 0, bigLength: 0),
            frames: [frame])
        Self.expectCleanRun(session)
        #expect(session.clientLines.count == 1, "expected one client line, got \(session.clientLines.count)")
        let reply = session.clientLines.first
        let relayed = reply == Self.smallReply(rawID: Self.jsonString("big2"))
        #expect(relayed, "the client did not get the backend's reply: \(Self.describe(reply))")
        #expect(session.primaryFrames.count == 2, "the primary should receive the handshake and the frame, got \(session.primaryFrames.count) frames")
        #expect(session.primaryFrames.last == 4_194_304, "the primary should receive the frame at 4194304 bytes, got \(String(describing: session.primaryFrames.last))")
    }

    /// A frame one byte over the client cap is refused at the bridge, and no backend sees it. The
    /// refusal is -32700 with id null. The next request on the same session is answered normally.
    @Test("A client frame over 4 MiB is refused with -32700, and the session continues")
    func clientFrameOverCapIsRefusedAndSessionContinues() async throws {
        let over = Self.queryFrame(id: "over", totalLength: 4_194_305)
        let next = Self.smallRequest(id: "r2")
        let session = try await Self.runSession(
            primary: CapStubSpec(name: "alpha", bigFrame: 0, bigLength: 0),
            secondary: CapStubSpec(name: "beta", bigFrame: 0, bigLength: 0),
            frames: [over, next])
        Self.expectCleanRun(session)
        let lines = session.clientLines
        #expect(lines.count == 2, "expected a refusal and one reply, got \(lines.count) client lines")

        let refusal = lines.first.flatMap { Self.object($0) }
        let refusalError = refusal?["error"] as? [String: Any]
        let idIsNull = refusal?["id"] is NSNull
        let code = refusalError?["code"] as? Int
        let message = refusalError?["message"] as? String
        let hasResult = refusal?["result"] != nil
        #expect(idIsNull, "the refusal must carry id null: \(Self.describe(lines.first))")
        #expect(code == -32700, "the refusal must carry code -32700, got \(String(describing: code))")
        #expect(message == "client frame exceeds 4 MiB", "the refusal message is \(String(describing: message))")
        #expect(!hasResult, "the refusal must not carry a result")

        let second = lines.count > 1 ? lines[1] : nil
        let secondIsReply = second == Self.smallReply(rawID: Self.jsonString("r2"))
        #expect(secondIsReply, "the next request must be answered with its own reply: \(Self.describe(second))")

        // Only the handshake and r2 may reach the backend. The over-cap frame must not.
        #expect(session.primaryFrames.count == 2, "the backend should receive the handshake and r2 only, got \(session.primaryFrames)")
        #expect(session.primaryFrames.last == next.count, "the backend's last frame should be r2, got \(session.primaryFrames)")
    }

    /// A regular-file stdin holding one frame a byte over the client cap is refused, and the next
    /// line in the same file is answered. The built bridge runs as its own process with the file
    /// itself as fd 0, so this covers the file-backed read path, not the pipe path the other
    /// client-frame tests drive.
    @Test("A regular-file client frame over 4 MiB is refused with -32700, and the session continues",
          .timeLimit(.minutes(1)))
    func regularFileClientFrameIsRefusedWithBoundedMemoryAndSessionContinues() async throws {
        let binary = try #require(bridgeBinaryPath(), "the moot-bridge executable must be built")
        let scratch = try Self.makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let script = try Self.writeStubProgram(into: scratch)
        let primaryLog = scratch.appendingPathComponent("primary.log")
        let secondaryLog = scratch.appendingPathComponent("secondary.log")
        let config = BridgeConfig(
            backendA: BackendConfig(
                name: "alpha",
                command: Self.stubCommand(CapStubSpec(name: "alpha", bigFrame: 0, bigLength: 0),
                                          log: primaryLog, script: script),
                verbMap: Self.primaryVerbMap),
            backendB: BackendConfig(
                name: "beta",
                command: Self.stubCommand(CapStubSpec(name: "beta", bigFrame: 0, bigLength: 0),
                                          log: secondaryLog, script: script),
                verbMap: Self.secondaryVerbMap),
            primary: "alpha")
        let configURL = scratch.appendingPathComponent("config.json")
        try JSONEncoder().encode(config).write(to: configURL)

        let over = Self.queryFrame(id: "c1", totalLength: BridgeServer.clientFrameMaxBytes + 1)
        let next = Self.smallRequest(id: "after-file")
        let inputURL = scratch.appendingPathComponent("stdin.jsonl")
        try Data(over + [0x0A] + next + [0x0A]).write(to: inputURL)
        let input = try FileHandle(forReadingFrom: inputURL)
        defer { try? input.close() }

        let outputURL = scratch.appendingPathComponent("stdout.jsonl")
        let errorURL = scratch.appendingPathComponent("stderr.log")
        FileManager.default.createFile(atPath: outputURL.path, contents: nil)
        FileManager.default.createFile(atPath: errorURL.path, contents: nil)
        let output = try FileHandle(forWritingTo: outputURL)
        let errors = try FileHandle(forWritingTo: errorURL)
        defer { try? output.close(); try? errors.close() }

        let process = Process()
        process.executableURL = URL(fileURLWithPath: binary)
        process.arguments = ["--config", configURL.path]
        // A FileHandle for the file itself, not a pipe: a pipe would not test file stdin.
        process.standardInput = input
        process.standardOutput = output
        process.standardError = errors
        try process.run()
        let exited = try await waitForExit(process, within: childHangBound)
        try #require(exited, "bridge with regular-file stdin hung (\(childHangBound) deadline)")
        let stderrText = try String(contentsOf: errorURL, encoding: .utf8)
        #expect(process.terminationStatus == 0, "the bridge failed: \(stderrText)")

        let lines = Self.splitLines(Array(try Data(contentsOf: outputURL)))
        #expect(lines.count == 2, "expected a refusal and one reply, got \(lines.count) client lines")
        let refusal = lines.first.flatMap { Self.object($0) }
        let refusalError = refusal?["error"] as? [String: Any]
        let idIsNull = refusal?["id"] is NSNull
        let code = refusalError?["code"] as? Int
        let message = refusalError?["message"] as? String
        #expect(idIsNull, "the refusal must carry id null: \(Self.describe(lines.first))")
        #expect(code == -32700, "the refusal must carry code -32700, got \(String(describing: code))")
        #expect(message == "client frame exceeds 4 MiB", "the refusal message is \(String(describing: message))")

        let second = lines.count > 1 ? lines[1] : nil
        let secondIsReply = second == Self.smallReply(rawID: Self.jsonString("after-file"))
        #expect(secondIsReply, "the next request must be answered with its own reply: \(Self.describe(second))")

        // Only the handshake and the next request may reach the primary. The over-cap frame must not.
        let primaryFrames = Self.frameLengths(primaryLog)
        #expect(primaryFrames.count == 2, "the primary should receive the handshake and the next request only, got \(primaryFrames)")
        #expect(primaryFrames.last == next.count, "the primary's last frame should be the next request, got \(primaryFrames)")
        // A query is not mirrored, so the secondary sees its handshake only.
        let secondaryFrames = Self.frameLengths(secondaryLog)
        #expect(secondaryFrames.count == 1, "the secondary should receive its handshake only, got \(secondaryFrames)")
    }

    // MARK: - Backend replies

    /// A backend reply one byte under 16 MiB is relayed to the client byte for byte.
    // slow: 16 MiB at the S-29 cap, CPU-bound scan and parse in a debug build, no wait
    @Test("A backend reply one byte under 16 MiB is relayed to the client verbatim")
    func backendReplyOneByteUnderCapIsRelayed() async throws {
        let session = try await Self.runSession(
            primary: CapStubSpec(name: "alpha", bigFrame: 2, bigLength: 16_777_215),
            secondary: CapStubSpec(name: "beta", bigFrame: 0, bigLength: 0),
            frames: [Self.smallRequest(id: "r1")])
        Self.expectCleanRun(session)
        let lines = session.clientLines
        #expect(lines.count == 1, "expected one client line, got \(lines.count)")
        let line = lines.first ?? []
        #expect(line.count == 16_777_215, "the relayed line should be 16777215 bytes, got \(line.count)")
        let idOK = line.starts(with: Array("{\"jsonrpc\":\"2.0\",\"id\":\"r1\",".utf8))
        #expect(idOK, "the relayed line should carry id r1: \(Self.describe(line))")
        let verbatim = Self.bytesEqual(line, Self.bigReply(rawID: Self.jsonString("r1"), totalLength: 16_777_215))
        #expect(verbatim, "the relayed line is not the backend's reply: \(Self.describe(line))")
    }

    /// A backend reply exactly at 16 MiB is relayed to the client byte for byte.
    // slow: 16 MiB at the S-29 cap, CPU-bound scan and parse in a debug build, no wait
    @Test("A backend reply exactly at 16 MiB is relayed to the client verbatim")
    func backendReplyAtCapIsRelayed() async throws {
        let session = try await Self.runSession(
            primary: CapStubSpec(name: "alpha", bigFrame: 2, bigLength: 16_777_216),
            secondary: CapStubSpec(name: "beta", bigFrame: 0, bigLength: 0),
            frames: [Self.smallRequest(id: "r1")])
        Self.expectCleanRun(session)
        let lines = session.clientLines
        #expect(lines.count == 1, "expected one client line, got \(lines.count)")
        let line = lines.first ?? []
        #expect(line.count == 16_777_216, "the relayed line should be 16777216 bytes, got \(line.count)")
        let idOK = line.starts(with: Array("{\"jsonrpc\":\"2.0\",\"id\":\"r1\",".utf8))
        #expect(idOK, "the relayed line should carry id r1: \(Self.describe(line))")
        let verbatim = Self.bytesEqual(line, Self.bigReply(rawID: Self.jsonString("r1"), totalLength: 16_777_216))
        #expect(verbatim, "the relayed line is not the backend's reply: \(Self.describe(line))")
    }

    /// A backend reply over 16 MiB becomes a -32603 error for its own request. The bridge reads
    /// past the oversize line, so the next request is answered by the next reply.
    // slow: 16 MiB at the S-29 cap, CPU-bound scan in a debug build (the over-cap reply is dropped unparsed), no wait
    @Test("A backend reply over 16 MiB is an internal error to its request, and the session stays in step")
    func backendReplyOverCapIsInternalErrorAndStaysInStep() async throws {
        let session = try await Self.runSession(
            primary: CapStubSpec(name: "alpha", bigFrame: 2, bigLength: 16_777_217),
            secondary: CapStubSpec(name: "beta", bigFrame: 0, bigLength: 0),
            frames: [Self.smallRequest(id: "r1"), Self.smallRequest(id: "r2")])
        Self.expectCleanRun(session)
        let lines = session.clientLines
        #expect(lines.count == 2, "expected an error and one reply, got \(lines.count) client lines")

        let first = lines.first
        #expect((first?.count ?? Int.max) < 4_096, "the cap error must be a small reply, not a relayed oversized result")
        let error = first.flatMap { Self.object($0) }
        let errorObject = error?["error"] as? [String: Any]
        let keys = error.map { Set($0.keys) }
        let code = errorObject?["code"] as? Int
        let message = errorObject?["message"] as? String
        #expect(keys == Set(["jsonrpc", "id", "error"]), "the error reply must carry jsonrpc, id and error only: \(Self.describe(first))")
        #expect((error?["id"] as? String) == "r1", "the error reply must carry id r1: \(Self.describe(first))")
        #expect(code == -32603, "the error reply must carry code -32603, got \(String(describing: code))")
        #expect(message == "backend alpha reply exceeds 16 MiB", "the error message is \(String(describing: message))")

        let second = lines.count > 1 ? lines[1] : nil
        let secondIsReply = second == Self.smallReply(rawID: Self.jsonString("r2"))
        #expect(secondIsReply, "the next request must be answered with its own reply: \(Self.describe(second))")
    }

    // MARK: - Mirrored writes

    /// A mirrored write whose secondary reply is over 16 MiB counts one secondary failure. The
    /// reply is otherwise a valid write confirmation, so only the cap makes it a failure.
    // slow: 16 MiB at the S-29 cap, CPU-bound scan in a debug build (the over-cap reply is dropped unparsed), no wait
    @Test("A mirrored write whose secondary reply is over 16 MiB counts one secondary failure")
    func mirrorReplyOverCapCountsASecondaryFailure() async throws {
        let session = try await Self.runSession(
            primary: CapStubSpec(name: "alpha", bigFrame: 0, bigLength: 0),
            secondary: CapStubSpec(name: "beta", bigFrame: 2, bigLength: 16_777_217),
            frames: [Self.writeRequest(id: "w1")])
        Self.expectCleanRun(session)
        let lines = session.clientLines
        #expect(lines.count == 1, "expected one client line, got \(lines.count)")
        let primaryReply = lines.first == Self.smallReply(rawID: Self.jsonString("w1"))
        #expect(primaryReply, "the primary's reply must reach the client unchanged: \(Self.describe(lines.first))")
        #expect(session.primaryFrames.count == 2, "the primary must receive exactly the handshake and one write, got \(session.primaryFrames)")
        #expect(session.secondaryFrames.count == 2, "the mirrored write must reach the secondary, got \(session.secondaryFrames.count) frames")
        #expect(session.secondaryFailures == 1, "one over-cap mirror reply must count one secondary failure, got \(session.secondaryFailures)")
    }

    // MARK: - Handshake

    /// An initialize reply over 16 MiB fails the backend's start with the exact text. The reply
    /// is otherwise a valid initialize result, so only the cap fails it.
    // slow: 16 MiB at the S-29 cap, CPU-bound scan in a debug build (the over-cap reply is dropped unparsed), no wait
    @Test("An initialize reply over 16 MiB fails the backend start")
    func handshakeReplyOverCapFailsBackendStart() async throws {
        let scratch = try Self.makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let script = try Self.writeStubProgram(into: scratch)
        let config = BackendConfig(
            name: "alpha",
            command: Self.stubCommand(CapStubSpec(name: "alpha", bigFrame: 1, bigLength: 16_777_217),
                                      log: scratch.appendingPathComponent("alpha.log"),
                                      script: script),
            verbMap: Self.primaryVerbMap)
        do {
            let backend = try await Self.startWithin(config)
            await backend.transport.stop()
            Issue.record("startBackend returned a live backend for an initialize reply over 16 MiB")
        } catch let error as CapHarnessFailure {
            throw error
        } catch {
            let text = String(describing: error)
            #expect(text == "backend alpha initialize failed: backend alpha reply exceeds 16 MiB",
                    "the start failed with \(text)")
        }
    }
}

// MARK: - Harness types (file-private)

/// One stub backend: its config name, and the frame that gets the big reply.
private struct CapStubSpec: Sendable {
    let name: String
    /// The frame number answered with a reply of `bigLength` bytes. The handshake is frame 1.
    /// 0 means no big reply.
    let bigFrame: Int
    /// The byte length of that big reply, before its newline.
    let bigLength: Int
}

/// What one session produced, as the bridge and its stubs saw it.
private struct CapSession: Sendable {
    /// Each line the bridge wrote to the client, without its newline.
    let clientLines: [[UInt8]]
    /// True when `run` returned before the watchdog fired.
    let finished: Bool
    /// The error `run` threw, or nil.
    let runError: String?
    /// The byte length of each frame the primary received, the handshake first.
    let primaryFrames: [Int]
    /// The byte length of each frame the secondary received, the handshake first.
    let secondaryFrames: [Int]
    /// The bridge's secondary-failure count, read from its stats actor.
    let secondaryFailures: Int
}

/// A failure of the harness itself, such as a pipe that could not be made or a start that timed
/// out. It is distinct from an assertion about the bridge.
private struct CapHarnessFailure: Error, CustomStringConvertible {
    let description: String
}

/// Holds the server for the detached run task. `BridgeServer` is not `Sendable`, and the run
/// loop is its only user while the task runs.
private struct CapServerBox: @unchecked Sendable {
    let server: BridgeServer
}

/// Collects the client output from the reader thread. Locked, because the test reads it after
/// the reader has finished, or after a timeout while it may still be running.
private final class CapByteSink: Sendable {
    private let storage = Mutex<[UInt8]>([])

    func append(_ chunk: ArraySlice<UInt8>) {
        storage.withLock { $0.append(contentsOf: chunk) }
    }

    func snapshot() -> [UInt8] {
        storage.withLock { $0 }
    }
}

/// Resumes a checked continuation at most once. The watchdog and the awaited task can both try
/// to resume the same continuation, and the first to arrive wins.
private final class CapResumeOnce<Value: Sendable>: Sendable {
    private let pending: Mutex<CheckedContinuation<Value, Never>?>

    init(_ continuation: CheckedContinuation<Value, Never>) {
        pending = Mutex(continuation)
    }

    func resume(returning value: Value) {
        let continuation = pending.withLock { slot -> CheckedContinuation<Value, Never>? in
            let taken = slot
            slot = nil
            return taken
        }
        continuation?.resume(returning: value)
    }
}
