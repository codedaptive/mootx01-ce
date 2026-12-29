// MultiEstateMountCLI.swift
//
// The multi-estate mount surface, Swift port: the in-process runner its suites share. The
// groups C1 to C5 below are the test groups; the behaviour and texts are MOOTX01_CLI_SPEC § 5.17:
//
//   C1  `mootx01 db mount <name>`       mount a registered estate beside the active one
//   C2  `mootx01 db unmount <name>`     take a mounted estate off the mounted list
//   C3  `mootx01 db list`               marks: " (active)", " (mounted)", or nothing
//   C4  `mootx01 serve --mount <name>`  argument refusals that fire before the port hunt
//                                       and before any estate opens, and where the line of
//                                       a skipped mount falls (MultiEstateMountSkipTests.swift
//                                       runs the skipping serves to their end)
//   C5  `mootx01 status`                a "Recorded mounts:" section from the catalog
//
// C1 and C2 are MultiEstateMountDbTests (MultiEstateMountDbTests.swift and
// MultiEstateMountDbTests+Unmount.swift), C3 MultiEstateMountListTests.swift, C4
// MultiEstateMountServeTests (MultiEstateMountServeTests.swift and its `+` files), C5
// MultiEstateMountStatusTests.swift. The scratch area is MultiEstateMountScratch.swift.
//
// The pure mount-set function `ServeMounts.names(...)`, which decides the estates a
// resident mounts beside the one it serves, is tested in the unit target
// (MultiEstateMountSetTests.swift).
//
// The commands run in this process through `Mootx01.parseAsRoot`, not as child
// processes. A child process would read and write the user's real catalog: its
// configuration directory comes from the home directory, and no environment value
// moves it. Each suite carries the `.catalogScope` trait (CatalogScope.swift), so each
// test case reads and writes its own temporary catalog, bound for its task tree only,
// and the suites run in parallel. They also carry `.sharesProcessEnvironment`
// (ProcessEnvironmentGate.swift), so none runs while the drain test sets the process
// environment.
//
// Output is captured through the CLI's writer seam (`Mootx01Output.writer`): each run
// binds a writer for its own task tree, so runs side by side capture their own bytes.
// Stdout is captured too, because the contract compares bytes. The mootx01 module's text
// writes (print, Logging and Mootx01Output) go through the writer. Lines other modules
// write (AriaMcpKit, GeniusLocusKit) go to the process's descriptors, so no expected text
// here relies on them, and an empty-stderr check covers this module's writes only. The
// environment `serve` reads is bound the same way (`Mootx01Environment.override`), never
// set on the process.
//
// A serve whose refusal did NOT fire would start the resident daemon, which never
// returns unless the test binds the transport seam (`MountSkipServe.run` does). Every
// run therefore awaits a completion event bounded by a timeout. A timed-out run
// reports `timedOut`, and fails the test.
// The orphaned task is not cancelled, because
// the daemon cannot be stopped from here; the failure path leaves it running until the
// test process exits.

#if os(macOS)
import ArgumentParser
import Foundation
@testable import MootInstallerCore
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

/// Runs `mootx01 <arguments>` in this process and captures what the mootx01 module prints.
enum MultiEstateMountCLI {

    /// Run `arguments` with `environment` applied, capturing stdout and stderr.
    ///
    /// The run's environment is the caller's (`Mootx01Environment.current`, so an
    /// enclosing binding such as `FormatStampFixture.withSubjectRiderOff` holds) without
    /// `MOOTX01_FROZEN` and `MOOTX01_HTTP_PORT`, so the developer's shell cannot turn a
    /// stdio serve into a frozen one or the reverse; `environment` is applied on top, a nil
    /// value removing the variable. The process environment is never changed.
    /// The catalog is the caller's `.catalogScope`; `scratch` is the area it belongs to.
    static func run(_ arguments: [String],
                    in scratch: MultiEstateMountScratch,
                    environment: [(String, String?)] = [],
                    timeout: Duration = .seconds(20)) async throws -> MultiEstateMountRun {
        var variables = Mootx01Environment.current
        variables["MOOTX01_FROZEN"] = nil
        variables["MOOTX01_HTTP_PORT"] = nil
        for (key, value) in environment { variables[key] = value }

        let completion = MultiEstateMountCompletion()
        let platformLog = PlatformLogRecorder()
        let stdout = CapturedText()
        let stderr = CapturedText()
        // The run's task inherits the writer, the environment and the sink, so the mootx01
        // module's output and platform-log entries are recorded here, not on fds 1 and 2 or
        // OSLog; other modules' lines still reach the process's descriptors.
        Mootx01Output.$writer.withValue(.init(standardOutput: { stdout.append($0) },
                                              standardError: { stderr.append($0) })) {
            Mootx01Environment.$override.withValue(variables) {
                ServeMounts.$platformLogSink.withValue({ platformLog.record($0) }) {
                    Task {
                        completion.finish(await MultiEstateMountCLI.execute(arguments))
                    }
                }
            }
        }
        let code = await completion.wait(timeout: timeout)
        return MultiEstateMountRun(
            exit: code ?? -1,
            stdout: stdout.value,
            stderr: stderr.value,
            timedOut: code == nil,
            platformLog: platformLog.value)
    }

    static func capturingOutput<T>(
        _ body: () async throws -> T
    ) async rethrows -> (result: T, stdout: String, stderr: String) {
        let stdout = CapturedText()
        let stderr = CapturedText()
        let result = try await Mootx01Output.$writer.withValue(
            .init(standardOutput: { stdout.append($0) }, standardError: { stderr.append($0) })) {
            try await ResidentDaemonQuiesce.$emit.withValue({ stdout.append($0 + "\n") }) {
                try await body()
            }
        }
        return (result, stdout.value, stderr.value)
    }

    /// Parse and run `arguments` the way `main` would, and return the exit code.
    ///
    /// A parse error or a thrown `ExitCode` maps to the code `main` would exit with.
    /// `main` prints usage text for a parse error. Nothing is printed here, so the
    /// captured stderr holds only what the command itself wrote.
    static func execute(_ arguments: [String]) async -> Int32 {
        do {
            var parsed = try Mootx01.parseAsRoot(arguments)
            if var asynchronous = parsed as? any AsyncParsableCommand {
                try await asynchronous.run()
            } else {
                try parsed.run()
            }
            return 0
        } catch let code as ExitCode {
            return code.rawValue
        } catch {
            return Mootx01.exitCode(for: error).rawValue
        }
    }
}

#endif
