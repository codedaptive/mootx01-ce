import Foundation

/// Breaches of one run's exit status and exact stream bytes. Each breach names the vector, so one
/// failing run lists every way it broke. An empty list means the run matched.
public func outcomeBreaches(
    _ label: String,
    _ run: ConvertRun,
    exit: Int32,
    stdout: String,
    stderr: String
) -> [String] {
    var breaches: [String] = []
    if run.exitCode != exit {
        let got = run.exitCode.map { String($0) } ?? "a signal"
        breaches.append("\(label): exit \(got), want \(exit)")
    }
    if run.stdout != Data(stdout.utf8) {
        breaches.append("\(label): stdout \(run.stdoutText.debugDescription), want \(stdout.debugDescription)")
    }
    if run.stderr != Data(stderr.utf8) {
        breaches.append("\(label): stderr \(run.stderrText.debugDescription), want \(stderr.debugDescription)")
    }
    return breaches
}
