// DaemonServiceTarget.swift
//
// Which launchd job the service routes act on (MOOT_MGR_SPEC §17.4): the
// daemon's LaunchAgent in the current user's GUI domain. Every value comes from
// the process's own identity, never from a request or from `$HOME`;
// `current()` names its one fallback.

import Foundation
import MootProductIdentity

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// The daemon's launchd job for one user.
struct DaemonServiceTarget: Equatable, Sendable {
    let uid: UInt32
    let label: String
    let homePath: String

    /// The user's GUI domain, `gui/<uid>`.
    var domain: String { "gui/\(uid)" }

    /// The service target, `gui/<uid>/<label>`.
    var service: String { "\(domain)/\(label)" }

    /// The job's plist, `<home>/Library/LaunchAgents/<label>.plist`.
    var plistPath: String { "\(homePath)/Library/LaunchAgents/\(label).plist" }

    /// The daemon provider's job for this process's user. The home comes from the
    /// password database, which reads no environment variable; only if that lookup
    /// fails is it Foundation's home directory, whose source this code does not check.
    static func current() -> DaemonServiceTarget {
        let uid = getuid()
        let home = getpwuid(uid).flatMap { $0.pointee.pw_dir.map { String(cString: $0) } }
        return DaemonServiceTarget(
            uid: uid,
            label: MootProductIdentity.Services.daemonProviderLaunchAgentLabel,
            homePath: home ?? FileManager.default.homeDirectoryForCurrentUser.path
        )
    }
}
