// UpgradeCommand+runConvergenceInNewBinary.swift
//
// Re-execute the freshly installed binary to converge in its code
// (macOS only).

import Foundation

#if os(macOS)
extension UpgradeCommand {
    /// Re-execute the freshly installed binary to run `runConvergence` in its
    /// code. Only launch failure permits convergence in the parent image.
    ///
    /// stdout/stderr are inherited, so the child's progress lines appear inline
    /// and the operator sees one continuous upgrade transcript. The arguments
    /// are `convergenceChildArguments`: `--no-restart` is forwarded when the
    /// operator passed it or when `agentsHeldByParent`. The environment is
    /// `convergenceChildEnvironment`: the release payload directory
    /// (`RequiredModels.payloadDirectoryEnvironmentKey`) and, when held, the
    /// hold marker; a binary that predates either ignores it, so a
    /// downgrade's re-exec still parses.
    func runConvergenceInNewBinary(binaryPath: String, home: URL, payloadDirectory: URL,
                                           agentsHeldByParent: Bool) async -> ChildConvergenceOutcome {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: binaryPath)
        process.arguments = Self.convergenceChildArguments(
            db: db, noRestart: noRestart, agentsHeldByParent: agentsHeldByParent)
        // The child inherits this process's environment (MOOTX01_REPO, the
        // vault and rider values the steps read) so the re-exec converges
        // under the same settings.
        process.environment = Self.convergenceChildEnvironment(
            base: ProcessInfo.processInfo.environment, payloadDirectory: payloadDirectory.path,
            agentsHeldByParent: agentsHeldByParent)
        // Flush before handing the fd to the child. `print` writes to a
        // block-buffered stdout whenever it is not a TTY (a redirect, a log file,
        // CI), so the parent's "Installed: ..." lines would otherwise sit in this
        // process's buffer until exit and land AFTER the child's output —
        // producing a transcript that reads as though convergence happened before
        // the install. The child writes to the inherited descriptor directly.
        fflush(stdout)
        return Self.executeConvergenceChild(process)
    }
}
#endif
