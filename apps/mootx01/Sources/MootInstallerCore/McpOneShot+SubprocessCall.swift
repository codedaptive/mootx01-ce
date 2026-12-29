// McpOneShot+SubprocessCall.swift
//
// One-shot MCP-over-stdio: the subprocess exchange. Overview: McpOneShot.swift.

import Foundation

extension McpOneShot {

    /// Run the one-shot exchange with explicit spacing for the subprocess's frame processing.
    internal static func subprocessCall(
        binaryPath: String,
        serveArgs: [String],
        frame: String,
        expectID: Any?,
        clientName: String,
        settle: Settle
    ) async throws -> [String: Any]? {
        let initRequest = encodeFrame(id: 1, method: "initialize", params: [
            "protocolVersion": "2024-11-05",
            "capabilities": [:] as [String: Any],
            "clientInfo": ["name": clientName, "version": "1.0.0"]
        ])
        let initializedNotif = encodeFrame(id: nil, method: "initialized", params: [:] as [String: Any])

        let process = Process()
        process.executableURL = URL(fileURLWithPath: binaryPath)
        process.arguments = serveArgs

        let stdinPipe = Pipe()
        let stdoutPipe = Pipe()
        // A frame written to a subprocess that has exited, or closed its
        // stdin, must fail with EPIPE (`writeFailed`), not raise SIGPIPE,
        // whose default action ends this process.
        // Every pipe end close-on-exec, as soon as the pipes exist: a process another
        // thread spawns without closing inherited descriptors would otherwise hold our
        // ends open, so a dead child's write would never fail and its stdout never end
        // This narrows the
        // window to the instant between pipe() and these calls; it does not close it.
        // The child still gets its ends: they are duplicated onto its 0 and 1.
        for end in [stdinPipe.fileHandleForReading, stdinPipe.fileHandleForWriting, stdoutPipe.fileHandleForReading, stdoutPipe.fileHandleForWriting] {
            _ = fcntl(end.fileDescriptor, F_SETFD, FD_CLOEXEC)
        }
        guard fcntl(stdinPipe.fileHandleForWriting.fileDescriptor, F_SETNOSIGPIPE, 1) == 0 else {
            throw McpOneShotError.writeFailed("F_SETNOSIGPIPE failed (errno \(errno))")
        }
        process.standardInput = stdinPipe
        process.standardOutput = stdoutPipe
        // INHERIT the parent's stderr rather than piping it. A captured-but-
        // never-drained stderr pipe deadlocks any tool that writes more than
        // the OS pipe buffer (~64KB) to stderr: the child blocks in fputs()
        // once the buffer fills while the parent blocks in
        // readDataToEndOfFile() on stdout, so neither side progresses.
        // `moot_palace_import` emits a progress line every 10 records (~4,800
        // lines for a 48K-drawer palace), which overflows the buffer and
        // hangs the import. Inheriting forwards the child's live progress
        // straight to the parent's stderr and removes the pipe entirely.
        // For botLink this is also the strict stdout/stderr separation
        // contract: serve banners land on stderr, never in the JSON stdout.
        process.standardError = FileHandle.standardError

        let terminationWaiter = ProcessTerminationWaiter()
        process.terminationHandler = { _ in
            terminationWaiter.signalTermination()
        }
        do {
            try process.run()
        } catch {
            process.terminationHandler = nil
            throw error
        }

        let inputHandle = stdinPipe.fileHandleForWriting
        let outputHandle = stdoutPipe.fileHandleForReading
        let stdoutRead = Task.detached { @Sendable () -> Data in
            outputHandle.readDataToEndOfFile()
        }
        var stdinClosed = false
        defer {
            if !stdinClosed {
                inputHandle.closeFile()
            }
            if process.isRunning {
                process.terminate()
            }
        }
        // The throwing write: the non-throwing `write(_:)` raises an
        // Objective-C exception on EPIPE, which would end this process too.
        func writeLine(_ msg: String) throws {
            do { try inputHandle.write(contentsOf: Data((msg + "\n").utf8)) } catch {
                throw McpOneShotError.writeFailed("\(error)")
            }
        }

        try writeLine(initRequest)
        try await settle.afterInitializeWait?()
        // Allow the server to process initialize before initialized and the call.
        try await Task.sleep(for: settle.afterInitialize)
        try writeLine(initializedNotif)
        try writeLine(frame)

        // Give the server time to process the call, then close stdin to
        // signal end-of-input so it exits cleanly.
        try await Task.sleep(for: settle.afterCall)
        inputHandle.closeFile()
        stdinClosed = true

        await terminationWaiter.waitForTermination()
        let outputData = await stdoutRead.value

        // Notification: one frame in, zero frames out. The drain above still
        // ran so the subprocess processed the frame before stdin closed.
        guard let expectID else { return nil }

        let lines = String(decoding: outputData, as: UTF8.self)
            .split(separator: "\n", omittingEmptySubsequences: true)

        for line in lines {
            guard let data = line.data(using: .utf8),
                  let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
                  let id = obj["id"],
                  // Foundation object equality: NSNumber for Int ids,
                  // NSString for String ids — both bridge transparently.
                  (id as? NSObject)?.isEqual(expectID) == true else { continue }
            return obj
        }

        throw McpOneShotError.noResponse
    }
}
