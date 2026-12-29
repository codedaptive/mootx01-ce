#if os(macOS)
import Darwin
import Dispatch
import Foundation

/// One mootai child process and its pipes. Frames are written one at a time
/// on a serial queue and read on a thread of their own, in order
/// (`MootAIProcess+Frames.swift`); its stop is in `MootAIProcess+Stop.swift`.
final class MootAIProcess: @unchecked Sendable {
    let process: Process
    let stdin: FileHandle
    let stdout: FileHandle
    /// Parent ends whose peers belong to this launch: stdin's writer and stdout's reader.
    /// Keep this process wrapper alive and do not stop it during identity authentication.
    var parentPipeFDs: [Int32] { [stdin.fileDescriptor, stdout.fileDescriptor] }
    let writes = DispatchQueue(label: MootAIChild.subsystem + ".mootai.write")
    let lock = NSLock()
    var stopped = false
    var readerOwnsStdout = false
    /// Answers read from this child (the actor counts them, under its isolation).
    var answers = 0
    /// Seconds a graceful stop of this child waits for it to exit after its
    /// stdin closes before it kills it. The reap of the kill is given the same
    /// number of seconds (`reapDeadlineSeconds`).
    let graceSeconds: TimeInterval
    /// The reap observation this child's reaps consult: whether the process
    /// counts as still running. Set by the actor (`setReapObservation`); the
    /// reap after a kill and the background reap of an unreaped child consult it.
    let reapObservation: @Sendable (Process) -> Bool

    /// How long the reap of this child's kill is waited for: its graceful-exit
    /// seconds. A child unreaped past it is reported as not reaped (`stop`).
    var reapDeadlineSeconds: TimeInterval { graceSeconds }

    /// Whether the reap observation sees this child as exited: the background
    /// reap of a child that outlived its reap deadline polls this.
    var hasExited: Bool { !reapObservation(process) }

    /// The default for `graceSeconds`: how long a graceful stop waits for the
    /// child to exit after stdin closes before it kills it, so a child wedged in
    /// its unload cannot hold the caller past this period and the reap deadline
    /// (the same number of seconds) that follows the kill.
    static let gracefulExitSeconds: TimeInterval = 5

    /// Retain the launched process and its parent pipe ends with its graceful-stop budget.
    private init(process: Process, stdin: FileHandle, stdout: FileHandle, graceSeconds: TimeInterval,
                 reapObservation: @escaping @Sendable (Process) -> Bool) {
        self.process = process
        self.stdin = stdin
        self.stdout = stdout
        self.graceSeconds = graceSeconds
        self.reapObservation = reapObservation
    }

    /// Start `process` as a mootai child (`start`), whose graceful stop waits
    /// `graceSeconds` for it to exit before it kills it, and then waits up to
    /// `graceSeconds` for the kill to be reaped. `reapObservation` is the reap
    /// seam (default `{ $0.isRunning }`): the reaps ask it whether the process is
    /// still running.
    ///
    /// - Throws: `MootAIFailure.unavailable` when the process cannot start.
    static func launch(_ process: Process, graceSeconds: TimeInterval,
                       reapObservation: @escaping @Sendable (Process) -> Bool = { $0.isRunning }) throws -> MootAIProcess {
        let (stdin, stdout) = try start(process, name: "mootai")
        return MootAIProcess(process: process, stdin: stdin, stdout: stdout, graceSeconds: graceSeconds,
                             reapObservation: reapObservation)
    }

    static func start(_ process: Process, name: String) throws -> (stdin: FileHandle, stdout: FileHandle) {
        let input = Pipe()
        let output = Pipe()
        let ends = [input.fileHandleForReading, input.fileHandleForWriting, output.fileHandleForReading, output.fileHandleForWriting]
        for end in ends {
            _ = fcntl(end.fileDescriptor, F_SETFD, FD_CLOEXEC)
        }
        guard fcntl(input.fileHandleForWriting.fileDescriptor, F_SETNOSIGPIPE, 1) == 0 else {
            let failure = MootAIFailure.unavailable("start \(name): F_SETNOSIGPIPE failed (errno \(errno))")
            for end in ends { try? end.close() }
            throw failure
        }
        process.standardInput = input
        process.standardOutput = output
        process.standardError = FileHandle.standardError
        do { try process.run() } catch {
            for end in ends { try? end.close() }
            throw MootAIFailure.unavailable("start \(name): \(error)")
        }
        return (input.fileHandleForWriting, output.fileHandleForReading)
    }

    /// A teardown: it kills and reaps the child with the same bounded wait, and
    /// nothing follows it that could use the result. It then closes stdout's read
    /// end unless a frame reader owns it (`readFrames`), which closes it itself
    /// once its reading ends.
    deinit {
        stop(graceful: false)
        lock.lock()
        let readerOwns = readerOwnsStdout
        lock.unlock()
        if !readerOwns { try? stdout.close() }
    }
}
#endif
