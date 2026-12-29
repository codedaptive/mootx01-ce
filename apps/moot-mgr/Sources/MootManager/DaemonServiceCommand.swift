// DaemonServiceCommand.swift
//
// The four launchctl argument arrays the service routes use (MOOT_MGR_SPEC
// §17.4). Every element comes from `DaemonServiceTarget`; nothing from a request
// ever becomes an argument.

/// launchctl argument arrays for one target.
enum DaemonServiceCommand {
    /// `print gui/<uid>/<label>`: the job's state.
    static func print(_ target: DaemonServiceTarget) -> [String] { ["print", target.service] }

    /// `kickstart gui/<uid>/<label>`: run a loaded job.
    static func kickstart(_ target: DaemonServiceTarget) -> [String] { ["kickstart", target.service] }

    /// `bootstrap gui/<uid> <plist>`: load the job from its plist.
    static func bootstrap(_ target: DaemonServiceTarget) -> [String] { ["bootstrap", target.domain, target.plistPath] }

    /// `bootout gui/<uid>/<label>`: unload the job, which stops it even under
    /// KeepAlive.
    static func bootout(_ target: DaemonServiceTarget) -> [String] { ["bootout", target.service] }
}
