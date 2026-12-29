import Foundation
import os

/// A NUL-terminated copy of `bytes` in C memory, for argv and envp. The bytes are copied as they
/// are, so a non-UTF-8 argument reaches the child unchanged. The caller frees it.
private func cStringCopy(_ bytes: [UInt8]) -> UnsafeMutablePointer<CChar> {
    let p = UnsafeMutablePointer<CChar>.allocate(capacity: bytes.count + 1)
    for (i, byte) in bytes.enumerated() {
        p[i] = CChar(bitPattern: byte)
    }
    p[bytes.count] = 0
    return p
}

/// Reads `fd` to end of file and closes it. A read that fails for any reason other than an
/// interrupted call ends the read with what arrived.
private func readToEnd(_ fd: Int32) -> Data {
    defer { close(fd) }
    var data = Data()
    var buffer = [UInt8](repeating: 0, count: 4096)
    while true {
        let n = read(fd, &buffer, buffer.count)
        if n > 0 {
            data.append(contentsOf: buffer[0..<n])
        } else if n == 0 || errno != EINTR {
            return data
        }
    }
}

private let convertRunLogger = Logger(subsystem: "com.mootx01.kit", category: "EstateEncryptionTests")

/// Runs the binary with `arguments`, each one raw bytes, and captures its exit status and both
/// streams. The child inherits this process's environment. `workingDirectory` applies to the child
/// alone, so parallel tests never share a current directory. The spawn opens stdin from /dev/null,
/// redirects stdout and stderr to its own pipes, and closes other descriptors by default so parallel
/// children do not keep each other's streams open.
///
/// `posix_spawn` takes raw C strings, so no argument passes through `String`. Both streams are
/// read to end of file in turn. The binary writes a few hundred bytes at most to either stream,
/// far under a pipe's buffer, so reading one stream first cannot block the other.
/// On a successful run, an OSLog timing line records the pid, setup duration, and cumulative
/// spawn, stream-read and waitpid return times in milliseconds. It distinguishes teardown after
/// both pipes reach EOF from setup, spawn, the child's run and reads, for the machine-level exit
/// stall outside the repo recorded in S-358. It logs no arguments or stream contents.
/// View it with `log show --predicate 'subsystem == "com.mootx01.kit" AND category == "EstateEncryptionTests"'`.
public func runConvert(_ arguments: [[UInt8]], workingDirectory: URL? = nil) throws -> ConvertRun {
    let entryTime = clock_gettime_nsec_np(CLOCK_UPTIME_RAW)
    let exe = try convertBinary()

    let argvPointers = ([raw(exe.path)] + arguments).map { cStringCopy($0) }
    let envPointers = ProcessInfo.processInfo.environment.map { entry in
        cStringCopy(raw("\(entry.key)=\(entry.value)"))
    }
    defer {
        (argvPointers + envPointers).forEach { $0.deallocate() }
    }
    let argv: [UnsafeMutablePointer<CChar>?] = argvPointers.map { Optional($0) } + [nil]
    let envp: [UnsafeMutablePointer<CChar>?] = envPointers.map { Optional($0) } + [nil]

    var attr: posix_spawnattr_t? = nil
    let attrInitStatus = posix_spawnattr_init(&attr)
    guard attrInitStatus == 0 else {
        throw HarnessFailure(description: "posix_spawnattr_init for the convert run failed: errno \(attrInitStatus)")
    }
    defer { posix_spawnattr_destroy(&attr) }
    let attrFlagsStatus = posix_spawnattr_setflags(&attr, Int16(POSIX_SPAWN_CLOEXEC_DEFAULT))
    guard attrFlagsStatus == 0 else {
        throw HarnessFailure(description: "posix_spawnattr_setflags for the convert run failed: errno \(attrFlagsStatus)")
    }

    var outFds: [Int32] = [0, 0]
    var errFds: [Int32] = [0, 0]
    guard pipe(&outFds) == 0, pipe(&errFds) == 0 else {
        throw HarnessFailure(description: "pipe for the convert run failed: errno \(errno)")
    }
    // Mark each end close-on-exec for other spawn paths that honor FD_CLOEXEC; setting it
    // after pipe() is not atomic, and fcntl errors are ignored. For runConvert children,
    // POSIX_SPAWN_CLOEXEC_DEFAULT also closes unrelated ends, including during that window;
    // the file actions open /dev/null for stdin and duplicate this child's output ends.
    for fd in outFds + errFds {
        _ = fcntl(fd, F_SETFD, FD_CLOEXEC)
    }

    // On Darwin posix_spawn_file_actions_t is an opaque pointer typedef, not a struct, so it has no
    // zero-argument initializer. The init call allocates the object into this optional pointer.
    var actions: posix_spawn_file_actions_t? = nil
    posix_spawn_file_actions_init(&actions)
    defer { posix_spawn_file_actions_destroy(&actions) }
    let openStatus = posix_spawn_file_actions_addopen(&actions, STDIN_FILENO, "/dev/null", O_RDONLY, 0)
    guard openStatus == 0 else {
        for fd in outFds + errFds { close(fd) }
        throw HarnessFailure(description: "posix_spawn_file_actions_addopen for the convert run failed: errno \(openStatus)")
    }
    posix_spawn_file_actions_adddup2(&actions, outFds[1], STDOUT_FILENO)
    posix_spawn_file_actions_adddup2(&actions, errFds[1], STDERR_FILENO)
    if let workingDirectory {
        posix_spawn_file_actions_addchdir(&actions, workingDirectory.path)
    }

    var pid: pid_t = 0
    let spawnStart = clock_gettime_nsec_np(CLOCK_UPTIME_RAW)
    let spawnStatus = posix_spawn(&pid, exe.path, &actions, &attr, argv, envp)
    let spawnReturn = clock_gettime_nsec_np(CLOCK_UPTIME_RAW)
    // The parent closes its write ends; EOF arrives once every holder of a write end closes it.
    close(outFds[1])
    close(errFds[1])
    guard spawnStatus == 0 else {
        close(outFds[0])
        close(errFds[0])
        throw HarnessFailure(description: "posix_spawn of \(exe.path) failed: errno \(spawnStatus)")
    }

    let stdout = readToEnd(outFds[0])
    let stdoutEOF = clock_gettime_nsec_np(CLOCK_UPTIME_RAW)
    let stderr = readToEnd(errFds[0])
    let stderrEOF = clock_gettime_nsec_np(CLOCK_UPTIME_RAW)
    var status: Int32 = 0
    while waitpid(pid, &status, 0) == -1 && errno == EINTR {}
    let waitReturn = clock_gettime_nsec_np(CLOCK_UPTIME_RAW)
    // The wait status packs the terminating signal in its low seven bits (zero for a normal exit)
    // and the exit status in bits 8 to 15. WIFEXITED and WEXITSTATUS are C macros, so Swift
    // decodes the bits directly.
    let exitCode: Int32? = (status & 0x7f) == 0 ? (status >> 8) & 0xff : nil
    // Record setup from entry and the spawn return, stdout and stderr read returns, and waitpid
    // return from just before spawn, in milliseconds, with the pid. When the child's descriptors
    // close and both pipes reach EOF before waitpid returns, the gap shows teardown separately
    // from spawn, the child's run and reads (S-358: a machine-level exit stall outside the repo).
    convertRunLogger.notice("""
        runConvert pid=\(pid, privacy: .public) setup_ms=\((spawnStart - entryTime) / 1_000_000, privacy: .public) \
        spawn_return_ms=\((spawnReturn - spawnStart) / 1_000_000, privacy: .public) stdout_eof_ms=\((stdoutEOF - spawnStart) / 1_000_000, privacy: .public) \
        stderr_eof_ms=\((stderrEOF - spawnStart) / 1_000_000, privacy: .public) waitpid_return_ms=\((waitReturn - spawnStart) / 1_000_000, privacy: .public)
        """)
    return ConvertRun(exitCode: exitCode, stdout: stdout, stderr: stderr)
}
