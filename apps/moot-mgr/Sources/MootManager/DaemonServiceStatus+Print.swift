// DaemonServiceStatus+Print.swift
//
// Reads the state of a loaded job from `launchctl print` output (MOOT_MGR_SPEC
// §17.4). Only the job's own top-level lines count: they start with exactly one
// tab. Deeper lines describe nested sections (an endpoint's `state = active`,
// for one) and are ignored.

extension DaemonServiceStatus {
    /// The state `printOutput` reports for a loaded job, or nil when it has no
    /// top-level `state = ` line or a top-level `pid = ` is not a number in
    /// 1...Int32.max. The first top-level state wins; the job runs only when
    /// that state is exactly `running`.
    static func parse(printOutput: String) -> DaemonServiceStatus? {
        var state: Substring?
        var pid: Int32?
        for line in printOutput.split(separator: "\n") {
            guard line.hasPrefix("\t"), !line.hasPrefix("\t\t") else { continue }
            let field = line.dropFirst()
            if field.hasPrefix("state = ") {
                if state == nil { state = field.dropFirst("state = ".count) }
            } else if field.hasPrefix("pid = ") {
                let digits = field.dropFirst("pid = ".count)
                guard digits.allSatisfy({ ("0"..."9").contains($0) }), let value = Int32(digits), value > 0 else {
                    return nil
                }
                pid = value
            }
        }
        guard let state else { return nil }
        return DaemonServiceStatus(loaded: true, running: state == "running", pid: pid)
    }
}
