import Foundation

extension MCPStdioClient {

    // MARK: - stdio transport

    func launch() throws {
        #if os(macOS)
        // Resolve the program through /usr/bin/env so plain names like "mempalace-mcp"
        // are found via PATH. The argv array passes intact, and `extraEnv` entries
        // merge over the inherited environment.
        guard !program.isEmpty else {
            throw MCPClientError("empty program name")
        }
        let proc = Process()
        proc.executableURL = URL(fileURLWithPath: "/usr/bin/env")
        // /usr/bin/env receives [program, arg1, arg2, ...]; it resolves
        // `program` via PATH and exec's it with the remaining args.
        proc.arguments = [program] + args
        if !extraEnv.isEmpty {
            var env = ProcessInfo.processInfo.environment
            for (k, v) in extraEnv { env[k] = v }
            proc.environment = env
        }
        try launch(process: proc, input: Pipe(), output: Pipe())
        #else
        throw MCPClientError.unsupportedPlatform
        #endif
    }

    #if os(macOS)
    /// Wire `proc`'s stdin and stdout to `input` and `output`, its stderr to the
    /// null device, run it, and keep all three as this client's transport. This is
    /// the launch path ``connect()`` uses; tests supply their own process and
    /// pipes through it.
    ///
    /// - Parameters:
    ///   - proc: the configured, not yet running server process.
    ///   - input: the pipe whose read end becomes the server's stdin.
    ///   - output: the pipe whose write end becomes the server's stdout.
    func launch(process proc: Process, input: Pipe, output: Pipe) throws {
        // Suppress SIGPIPE on writes so a broken pipe becomes a typed error.
        // Foundation's Process on Darwin was observed to use POSIX_SPAWN_CLOEXEC_DEFAULT
        // in this SDK; that is not a documented guarantee. Marking the pipe ends
        // FD_CLOEXEC also guards against spawns without that flag holding them open
        // and preventing EPIPE or EOF. These calls are best effort and leave a window
        // between pipe creation and marking. Rust std's Command on Apple targets
        // uses pipe() then set_cloexec and spawns without that flag.
        for end in [input.fileHandleForReading, input.fileHandleForWriting, output.fileHandleForReading, output.fileHandleForWriting] {
            _ = fcntl(end.fileDescriptor, F_SETFD, FD_CLOEXEC)
        }
        guard fcntl(input.fileHandleForWriting.fileDescriptor, F_SETNOSIGPIPE, 1) == 0 else {
            throw MCPClientError("cannot mark the MCP server's stdin F_SETNOSIGPIPE (errno \(errno))")
        }
        proc.standardInput = input
        proc.standardOutput = output
        // Match the Rust client's .stderr(Stdio::null()). An unset standardError
        // inherits this process's fd 2, which can be any descriptor at that number,
        // including the read end of the stdin pipe just created. The server would
        // then hold its own stdin open through fd 2.
        proc.standardError = FileHandle.nullDevice
        try proc.run()
        self.process = proc
        self.inputPipe = input
        self.outputHandle = output.fileHandleForReading
    }
    #endif

    /// Write one newline-delimited JSON-RPC message and read one line back.
    func sendLine(_ requestData: Data) async throws -> Data {
        #if os(macOS)
        guard let input = inputPipe, let output = outputHandle else {
            throw MCPClientError("stdio transport not connected")
        }
        var line = requestData
        line.append(0x0A)  // '\n' — MCP stdio framing is one object per line.
        // The throwing write: the non-throwing `write(_:)` raises an
        // Objective-C exception on EPIPE, which would end this process too.
        do { try input.fileHandleForWriting.write(contentsOf: line) } catch {
            throw MCPClientError("write to the MCP server failed (it exited or closed its stdin): \(error)")
        }
        return try await readLine(from: output)
        #else
        throw MCPClientError.unsupportedPlatform
        #endif
    }

    /// Read bytes from stdout until a newline delimits one complete JSON-RPC
    /// message; return that message's bytes.
    private func readLine(from handle: FileHandle) async throws -> Data {
        while true {
            if let newlineIndex = outputBuffer.firstIndex(of: 0x0A) {
                let lineData = outputBuffer[outputBuffer.startIndex..<newlineIndex]
                outputBuffer.removeSubrange(outputBuffer.startIndex...newlineIndex)
                if lineData.isEmpty { continue }  // skip blank lines
                return Data(lineData)
            }
            let chunk = await readAvailableData(from: handle)
            if chunk.isEmpty {
                throw MCPClientError("stdio stream closed before a full message")
            }
            outputBuffer.append(chunk)
        }
    }

    /// Await the next stdout chunk without blocking the actor's executor: the
    /// blocking `availableData` read runs on a detached thread and the result
    /// hops back via the continuation. Empty chunk = EOF. (See the MCPStdioClient.swift
    /// header for why this is preferred over readabilityHandler.)
    private func readAvailableData(from handle: FileHandle) async -> Data {
        await withCheckedContinuation { continuation in
            Thread.detachNewThread {
                let data = handle.availableData
                continuation.resume(returning: data)
            }
        }
    }
}
