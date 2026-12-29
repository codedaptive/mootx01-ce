import Darwin
import Foundation

// Stays whole past 150 lines: the actor's members share its private state and the file-private BackendExitSignal; a split would widen access (small-files rule 3).

// RawMCPBackend.swift — a raw, verbatim, id-preserving stdio JSON-RPC forwarder
// to one MCP backend.
//
// The bridge must preserve the client's exact request ids on the primary path
// and pass arbitrary methods (initialize, tools/list, tools/call, notifications)
// through untouched, so it needs this lower-level forwarder rather than a
// verb-scoped client. The actor serializes calls, so a response is matched to
// its request by ORDERING on the single transport — the bridge issues one
// request at a time per backend.

/// Remembers exit even when Foundation reaps the child before teardown starts waiting.
private final class BackendExitSignal: @unchecked Sendable {
    private let lock = NSLock()
    private var exited = false
    private var waiters: [CheckedContinuation<Void, Never>] = []

    func resolve() {
        let pending = lock.withLock {
            exited = true
            let pending = waiters
            waiters.removeAll()
            return pending
        }
        for waiter in pending { waiter.resume() }
    }

    func wait() async {
        await withCheckedContinuation { continuation in
            let alreadyExited = lock.withLock {
                if exited { return true }
                waiters.append(continuation)
                return false
            }
            if alreadyExited { continuation.resume() }
        }
    }
}

/// Raw, verbatim, id-preserving stdio JSON-RPC forwarder to one MCP backend.
actor RawMCPBackend {
    let name: String
    private let command: String

    private var process: Process?
    private var exitSignal = BackendExitSignal()
    private var stopping: BackendExitSignal?
    private var inputPipe: Pipe?
    private var outputHandle: FileHandle?
    private var outputBuffer = Data()

    init(name: String, command: String) {
        self.name = name
        self.command = command
    }

    /// Launches the backend process. The command is operator-supplied and
    /// treated at CLI-argument trust level. It is parsed by `BackendCommand.parse`
    /// with shell-style quoting, so a program path containing spaces can be quoted.
    /// Leading `NAME=VALUE` tokens are passed to `/usr/bin/env` ahead of the program,
    /// which sets them in the child's environment.
    func start() throws {
        let parsed: BackendCommand
        do {
            parsed = try BackendCommand.parse(command)
        } catch {
            throw MCPError(description: "backend \(name) command is not usable: \(error)")
        }
        let proc = Process()
        proc.executableURL = URL(fileURLWithPath: "/usr/bin/env")
        proc.arguments = parsed.environment.map { "\($0.name)=\($0.value)" }
            + [parsed.program]
            + parsed.arguments
        let input = Pipe()
        let output = Pipe()
        // Mark each pipe end close-on-exec so unrelated spawned processes do not hold
        // the ends open and prevent stdin writes from failing or stdout from reaching EOF.
        // This leaves a window between pipe creation and these calls, and fcntl errors
        // are ignored. The child gets its ends duplicated onto descriptors 0 and 1.
        for end in [input.fileHandleForReading, input.fileHandleForWriting, output.fileHandleForReading, output.fileHandleForWriting] {
            _ = fcntl(end.fileDescriptor, F_SETFD, FD_CLOEXEC)
        }
        // A message written to a backend that has exited, or closed its
        // stdin, must fail with EPIPE (a typed `MCPError` from `write`), not
        // raise SIGPIPE, whose default action ends the bridge.
        guard fcntl(input.fileHandleForWriting.fileDescriptor, F_SETNOSIGPIPE, 1) == 0 else {
            throw MCPError(description: "cannot mark backend \(name)'s stdin F_SETNOSIGPIPE (errno \(errno))")
        }
        proc.standardInput = input
        proc.standardOutput = output
        let exitSignal = BackendExitSignal()
        proc.terminationHandler = { _ in exitSignal.resolve() }
        try proc.run()
        self.exitSignal = exitSignal
        self.process = proc
        self.inputPipe = input
        self.outputHandle = output.fileHandleForReading
    }

    /// Closes stdin, attempts SIGKILL if the child is running, and waits for Foundation's
    /// termination handler. Kill errors are ignored, so a failed kill can leave the wait pending.
    /// A concurrent second call waits for the same reap; with no child or pending reap, it
    /// returns immediately. Transport state is detached before waiting so a later start owns
    /// its own state. The stopped child's output handle stays alive until exit.
    func stop() async {
        let handle = outputHandle
        if let process {
            stopping = exitSignal
            self.process = nil
            inputPipe?.fileHandleForWriting.closeFile()
            inputPipe = nil
            outputHandle = nil
            outputBuffer.removeAll()
            if process.isRunning { kill(process.processIdentifier, SIGKILL) }
        }
        guard let stopping else { return }
        await stopping.wait()
        withExtendedLifetime(handle) { }
        if self.stopping === stopping { self.stopping = nil }
    }

    /// Sends one already-encoded JSON-RPC message (a request with an id) and
    /// returns the backend's response bytes verbatim. The actor serializes calls,
    /// so the response is matched to its request by ordering on the single
    /// transport — the bridge issues one request at a time per backend.
    func sendAndReceive(_ message: Data) async throws -> Data {
        guard let input = inputPipe, let output = outputHandle else {
            throw MCPError(description: "backend \(name) not started")
        }
        try write(message, to: input)
        return try await readLine(from: output)
    }

    /// Sends a JSON-RPC notification (no id, no response expected).
    func sendNotification(_ message: Data) throws {
        guard let input = inputPipe else {
            throw MCPError(description: "backend \(name) not started")
        }
        try write(message, to: input)
    }

    /// Writes one newline-terminated message to the backend's stdin. The
    /// throwing write: the non-throwing `write(_:)` raises an Objective-C
    /// exception on EPIPE, which would end the bridge too.
    private func write(_ message: Data, to input: Pipe) throws {
        var line = message
        line.append(0x0A)
        do { try input.fileHandleForWriting.write(contentsOf: line) } catch {
            throw MCPError(description: "backend \(name) is not reading (it exited or closed its stdin): \(error)")
        }
    }

    /// Reads one bounded newline-delimited reply, retaining CR and excluding LF from its size.
    /// An oversized reply is drained before throwing so the next exchange stays in step.
    private func readLine(from handle: FileHandle) async throws -> Data {
        var scannedCount = 0
        while true {
            // Bytes before scannedCount contain no newline; only scan newly appended bytes.
            if let nl = outputBuffer.dropFirst(scannedCount).firstIndex(of: 0x0A) {
                let length = outputBuffer.distance(from: outputBuffer.startIndex, to: nl)
                if length > Self.backendReplyMaxBytes {
                    outputBuffer.removeSubrange(outputBuffer.startIndex...nl)
                    throw ReplyTooLarge(backendName: name)
                }
                let lineData = outputBuffer[outputBuffer.startIndex..<nl]
                outputBuffer.removeSubrange(outputBuffer.startIndex...nl)
                scannedCount = 0
                if lineData.isEmpty { continue }
                return Data(lineData)
            }
            if outputBuffer.count > Self.backendReplyMaxBytes {
                // Retain at most the cap plus one read chunk. Drain the rest without appending
                // it, keeping only bytes AFTER its LF for the next reply. EOF is still fatal.
                outputBuffer.removeAll()
                while true {
                    let chunk = await readAvailableData(from: handle)
                    if chunk.isEmpty {
                        throw MCPError(description: "backend \(name) closed its stream")
                    }
                    if let nl = chunk.firstIndex(of: 0x0A) {
                        outputBuffer.append(contentsOf: chunk[chunk.index(after: nl)...])
                        throw ReplyTooLarge(backendName: name)
                    }
                }
            }
            scannedCount = outputBuffer.count
            let chunk = await readAvailableData(from: handle)
            if chunk.isEmpty {
                throw MCPError(description: "backend \(name) closed its stream")
            }
            outputBuffer.append(chunk)
        }
    }

    /// One-shot POSIX read of at most 64 KiB without blocking the actor executor.
    /// read(2) returns the bytes ready on the pipe without waiting to fill the chunk.
    /// The readability-handler alternative leaks continuations under repeated reads,
    /// so a detached thread resumes the continuation once this single read completes.
    private func readAvailableData(from handle: FileHandle) async -> Data {
        let descriptor = handle.fileDescriptor
        return await withCheckedContinuation { continuation in
            Thread.detachNewThread {
                var bytes = [UInt8](repeating: 0, count: 64 * 1_024)
                while true {
                    let count = bytes.withUnsafeMutableBytes {
                        Darwin.read(descriptor, $0.baseAddress, $0.count)
                    }
                    if count < 0, errno == EINTR { continue }
                    // A non-interrupt read error is a closed stream: readLine turns the
                    // empty chunk into the backend's typed closed-stream error. This
                    // non-throwing boundary never raises a FileHandle ObjC exception.
                    continuation.resume(returning: count > 0 ? Data(bytes.prefix(count)) : Data())
                    return
                }
            }
        }
    }
}
