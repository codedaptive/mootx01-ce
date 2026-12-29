// LaunchAgent+LaunchctlAuthorization.swift
//
// The launchctl seam and the home policy that decides whether launchctl may run.
// macOS-only: launchd is the platform's service manager.

import Foundation

#if os(macOS)
extension LaunchAgent {
    /// What a test puts in `launchctlExecutor`: given a launchctl argument vector,
    /// it returns the exit code and combined output /bin/launchctl would have produced.
    package typealias LaunchctlExecutor = @Sendable ([String]) -> (code: Int32, output: String)

    /// The in-process seam for launchctl. Nil in production, where `runLaunchctl`
    /// starts /bin/launchctl. A test binds a recorder with
    /// `$launchctlExecutor.withValue(...)`, so the call is observed and never spawned.
    /// It is a task-local, not an environment variable, so a subprocess cannot set it.
    /// No shipped code binds it. `runLaunchctl` reads it, and a subprocess CLI test runs
    /// with it nil, so that test is held to the home guard alone.
    @TaskLocal package static var launchctlExecutor: LaunchctlExecutor?

    /// The code `runLaunchctl` returns for a call it refused. It is not -1: -1 is what
    /// the Process path returns when /bin/launchctl cannot be started at all, so a
    /// caller can tell "refused, nothing ran" from "could not start".
    package static let launchctlRefusedCode: Int32 = -2

    /// The text every refusal carries. Callers print the detail verbatim, so this
    /// marker is how a reader recognises that launchd was not reached on purpose.
    package static let launchctlRefusalMarker = "launchd unavailable here"

    /// Whether launchctl may be issued for `targetHome`, given the process HOME and
    /// the real home. launchd keys jobs by `gui/<uid>/<label>`, not by any HOME a
    /// process is handed, so a scratch home isolates nothing. The answer therefore
    /// rests on two independent facts, and both must be the real home:
    ///
    /// - the home the command operates on (`targetHome`), and
    /// - the process HOME. `FileManager.homeDirectoryForCurrentUser` ignores HOME, so a
    ///   command can operate on the real home while the process runs under a
    ///   substituted HOME. The second leg refuses that combination.
    ///
    /// An unset or empty `processHome` carries no home at all, so it is read as the
    /// real home. All three paths are canonicalised before comparison (symlinks
    /// resolved, `.` and `..` and trailing slashes dropped): a symlink that points
    /// at the real home is the real home, and a scratch directory cannot pass by
    /// spelling itself differently.
    package static func launchctlAuthorized(targetHome: URL, processHome: String?, realHome: String) -> Bool {
        let real = canonicalPath(realHome)
        // An unset or empty HOME carries no home, so it is read as the real one.
        let processHomeIsReal: Bool
        if let processHome, !processHome.isEmpty {
            processHomeIsReal = canonicalPath(processHome) == real
        } else {
            processHomeIsReal = true
        }
        return canonicalPath(targetHome.path) == real && processHomeIsReal
    }

    /// The canonical spelling of `path`: symlinks resolved, `.` and `..` and trailing
    /// slashes dropped. `realpath(3)` is the filesystem's own resolution, so the policy
    /// compares what the path really points at rather than a Foundation rewrite of it.
    /// A path that does not exist cannot be resolved, so it is standardised instead. It
    /// then matches the real home only when spelled identically, which is the fail-closed
    /// direction for a scratch directory that was never created.
    private static func canonicalPath(_ path: String) -> String {
        var buffer = [CChar](repeating: 0, count: Int(PATH_MAX))
        if realpath(path, &buffer) != nil {
            // The buffer is NUL-terminated and padded to PATH_MAX. Decode only the bytes
            // before the first NUL, not the whole padded array.
            let bytes = buffer.prefix(while: { $0 != 0 }).map { UInt8(truncatingIfNeeded: $0) }
            return String(decoding: bytes, as: UTF8.self)
        }
        return URL(fileURLWithPath: path).standardizedFileURL.path
    }

    /// Whether launchctl may be issued for an operation on `homeDirectory` from this
    /// process: the policy in `launchctlAuthorized`, with the process HOME read from
    /// `environment` and the real home read from the password database. Fails
    /// closed: a uid with no password entry has no provable real home, so it is refused.
    ///
    /// - Parameters:
    ///   - homeDirectory: the home the calling operation acts on.
    ///   - environment: the environment whose `HOME` is the process HOME. It defaults to
    ///     the live process environment, which is what every production caller gets. A
    ///     test passes its own dictionary, so the HOME leg is exercised without changing
    ///     the HOME of the running test process.
    package static func launchctlPermitted(
        homeDirectory: URL,
        environment: [String: String] = ProcessInfo.processInfo.environment
    ) -> Bool {
        guard let realHome = realUserHome() else { return false }
        return launchctlAuthorized(
            targetHome: homeDirectory,
            processHome: environment["HOME"],
            realHome: realHome)
    }

    /// The home directory the password database records for this uid. It is the
    /// real home that `gui/<uid>` belongs to, and it does not change with HOME.
    /// Nil when the uid has no password entry.
    private static func realUserHome() -> String? {
        guard let entry = getpwuid(getuid()), let dir = entry.pointee.pw_dir else { return nil }
        return String(cString: dir)
    }

    /// The detail a refused call returns. It names both homes, so the reader can see
    /// which leg refused the call.
    static func refusalDetail(homeDirectory: URL) -> String {
        let processHome = ProcessInfo.processInfo.environment["HOME"] ?? "(unset)"
        let realHome = realUserHome() ?? "(no password entry for this uid)"
        return "\(launchctlRefusalMarker): HOME is \(processHome) and the home being operated on is \(homeDirectory.path); launchctl runs only when both are the real home \(realHome)"
    }
}
#endif
