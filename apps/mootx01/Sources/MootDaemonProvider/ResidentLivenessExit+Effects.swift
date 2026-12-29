// ResidentLivenessExit+Effects.swift
//
// The process-touching steps of the liveness exit (thread hand-off, fatal
// line, last-exit report, marker removal, exit), replaceable by tests.

import AriaMCP
import Foundation
import os

extension ResidentLivenessExit {
    /// The process-touching steps of the exit, replaceable by tests.
    public struct Effects: Sendable {
        /// Runs the exit off the calling thread.
        public var handOff: @Sendable (@escaping @Sendable () -> Void) -> Void
        /// Writes the fatal line.
        public var log: @Sendable (String) -> Void
        /// Writes the last-exit report line.
        public var writeReport: @Sendable (String) -> Void
        /// Removes one marker file.
        public var removeFile: @Sendable (URL) -> Void
        /// Ends the process with the code.
        public var terminate: @Sendable (Int32) -> Void

        public init(handOff: @escaping @Sendable (@escaping @Sendable () -> Void) -> Void,
                    log: @escaping @Sendable (String) -> Void,
                    writeReport: @escaping @Sendable (String) -> Void,
                    removeFile: @escaping @Sendable (URL) -> Void,
                    terminate: @escaping @Sendable (Int32) -> Void) {
            self.handOff = handOff
            self.log = log
            self.writeReport = writeReport
            self.removeFile = removeFile
            self.terminate = terminate
        }

        /// The steps built on the given primitives. A report line that cannot
        /// be written, or a marker that cannot be removed, is logged through
        /// `logLine` and the exit goes on: a broken stdout must not stop the
        /// marker removal or the exit. A marker that is already gone is not
        /// logged.
        public static func live(detach: @escaping @Sendable (@escaping @Sendable () -> Void) -> Void,
                                logLine: @escaping @Sendable (String) -> Void,
                                writeStandardOutput: @escaping @Sendable (Data) throws -> Void,
                                removeItem: @escaping @Sendable (URL) throws -> Void,
                                exitProcess: @escaping @Sendable (Int32) -> Void) -> Effects {
            Effects(
                handOff: detach,
                log: logLine,
                writeReport: { line in
                    do {
                        try writeStandardOutput(Data((line + "\n").utf8))
                    } catch {
                        logLine("gate-liveness: last-exit report not written: \(error)")
                    }
                },
                removeFile: { url in
                    do {
                        try removeItem(url)
                    } catch CocoaError.fileNoSuchFile {
                        return
                    } catch {
                        logLine("gate-liveness: marker not removed: \(url.path): \(error)")
                    }
                },
                terminate: exitProcess)
        }

        /// The real steps. The exit runs on a new thread because AriaMcpKit
        /// calls the reporter on the accept thread, which must not block
        /// (ARIA_MCP_SPEC §6.2). The report goes to stdout, which launchd
        /// redirects to the job's out log (for the bundled daemon, the
        /// provider log `ProviderLastExit.parse` reads); a resident serve's
        /// stdout carries no JSON-RPC, so the line cannot corrupt a transport.
        /// The fatal line (stderr) and the report (stdout) are both written
        /// with `writeWithoutBrokenPipeSignal`, so a closed stderr or stdout
        /// makes the write throw instead of killing the process.
        /// A report that cannot be written, or a marker that cannot be removed
        /// (other than one already gone), is logged to the unified log, and to
        /// stderr when stderr is open, and the exit goes on. The fatal line and
        /// the report are written straight to their file descriptors,
        /// unbuffered, before `exit` runs.
        public static let production = live(
            detach: { work in Thread.detachNewThread { work() } },
            logLine: { line in
                // A failed stderr write is dropped: there is nowhere left to
                // report it, and the unified log below still gets the line.
                try? writeWithoutBrokenPipeSignal(Data((line + "\n").utf8), to: .standardError)
                Logging.osLog.error("\(line, privacy: .public)")
            },
            writeStandardOutput: { try writeWithoutBrokenPipeSignal($0, to: .standardOutput) },
            removeItem: { try FileManager.default.removeItem(at: $0) },
            exitProcess: { exit($0) })

        /// Writes `data` to `handle` with SIGPIPE off for its descriptor. The
        /// hosts leave SIGPIPE at its default, so a write to a closed pipe
        /// would kill the process by signal before the marker removal and exit
        /// 75; with the flag set the write throws EPIPE instead.
        static func writeWithoutBrokenPipeSignal(_ data: Data, to handle: FileHandle) throws {
            // Result ignored: if the flag cannot be set, the write still runs.
            _ = fcntl(handle.fileDescriptor, F_SETNOSIGPIPE, 1)
            try handle.write(contentsOf: data)
        }
    }
}
