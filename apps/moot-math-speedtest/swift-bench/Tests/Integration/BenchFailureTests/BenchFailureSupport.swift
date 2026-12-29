// Tests/Integration/BenchFailureTests/BenchFailureSupport.swift
//
// The shared setup of the Bench failure parity suite: the bench executables,
// the subprocess runner, the sandbox and the assertions the suite's files share.
// It is the folder's one support file, so it holds every free helper the test
// files call and runs past 150 lines; the tests themselves stay in the
// FailureParityTests+<behaviour>.swift files beside it.
//
// The catalog-bench cases use the primitive `bitwise`: it is registered in both
// ports' catalogs (Harness PrimitiveRegistry, Rust registry.rs) and has a canonical
// vector file in docs/validation/substrate_math_performance/test-harness/vectors/.

import Foundation
import Testing

/// The bench executables under test, by the product name the bench machine runs.
enum Bench {
    static let stress = "stress-test"
    static let ml = "ml-bench"
    static let topK = "topk-bench"
    static let catalog = "catalog-bench"
    static let fdc = "fdc-bench"
}

/// The primitive the catalog-bench cases name. See the file header for why it.
let catalogPrimitive = "bitwise"

/// Marks this test module for `Bundle(for:)`. The bundle that holds it is the
/// `.xctest` bundle the make runner (xcodebuild, MOOT_SWIFT_XCODE=1) builds, and the
/// bench executables sit beside that bundle.
private final class TestBundleAnchor {}

/// Failures of the harness itself. Each one fails the test that raised it; none
/// is a skip.
enum BenchFailureError: Error, CustomStringConvertible {
    /// The test module is not inside a `.xctest` bundle, so the folder to search
    /// cannot be named.
    case notInTestBundle(String)
    /// The bench executable is not beside the test bundle, or is not executable.
    case missingExecutable(String)
    /// The subprocess outlived its deadline and was terminated.
    case timedOut(String)

    var description: String {
        switch self {
        case .notInTestBundle(let path):
            return "test module is not inside an .xctest bundle: \(path)"
        case .missingExecutable(let path):
            return "bench executable not found or not executable: \(path)"
        case .timedOut(let what):
            return "bench run did not finish in time: \(what)"
        }
    }
}

/// The built bench executable `name`, in the folder that holds this test bundle.
///
/// Under the make runner (xcodebuild, MOOT_SWIFT_XCODE=1) that folder is
/// `DerivedData/moot-swift/Build/Products/<config>/`, which holds the executables
/// beside the `.xctest` bundles. Throws when the file is absent, so a missing binary
/// fails the test and is never skipped.
///
/// - Parameter name: the executable's file name, such as `ml-bench`.
func benchExecutable(_ name: String) throws -> URL {
    let bundle = Bundle(for: TestBundleAnchor.self).bundleURL
    guard bundle.pathExtension == "xctest" else {
        throw BenchFailureError.notInTestBundle(bundle.path)
    }
    let url = bundle.deletingLastPathComponent().appendingPathComponent(name)
    guard FileManager.default.isExecutableFile(atPath: url.path) else {
        throw BenchFailureError.missingExecutable(url.path)
    }
    return url
}

/// What one run of a bench executable produced.
struct BenchRun {
    let terminationReason: Process.TerminationReason
    let terminationStatus: Int32
    let stdout: String
    let stderr: String

    /// How the run ended, in the words a failure message needs.
    var termination: String {
        terminationReason == .exit
            ? "exit \(terminationStatus)"
            : "uncaught signal \(terminationStatus)"
    }
}

/// Owns the subprocess and continuation; every access is serialized by `lock`.
private final class BenchProcess: @unchecked Sendable {
    private let lock = NSLock()
    private let process: Process
    private var continuation: CheckedContinuation<(Process.TerminationReason, Int32), any Error>?
    private var timeoutError: BenchFailureError?

    init(_ process: Process) {
        self.process = process
    }

    func start(_ continuation: CheckedContinuation<(Process.TerminationReason, Int32), any Error>,
               timeout: TimeInterval, description: String) {
        lock.withLock {
            self.continuation = continuation
            process.terminationHandler = { [self] _ in finished() }
            do {
                try process.run()
            } catch {
                process.terminationHandler = nil
                self.continuation = nil
                continuation.resume(throwing: error)
                return
            }
            DispatchQueue.global().asyncAfter(deadline: .now() + timeout) { [self] in
                deadlineExpired(description: description)
            }
        }
    }

    private func finished() {
        lock.withLock {
            guard let continuation else { return }
            self.continuation = nil
            process.terminationHandler = nil
            if let timeoutError {
                continuation.resume(throwing: timeoutError)
            } else {
                continuation.resume(returning: (process.terminationReason, process.terminationStatus))
            }
        }
    }

    private func deadlineExpired(description: String) {
        lock.withLock {
            guard continuation != nil, process.isRunning else { return }
            timeoutError = .timedOut(description)
            process.terminate()
            // Allow five seconds for SIGTERM, then force an exit if still running.
            // Only the termination handler resumes, so sandbox cleanup cannot race a live child.
            DispatchQueue.global().asyncAfter(deadline: .now() + 5) { [self] in
                lock.withLock {
                    guard continuation != nil, process.isRunning else { return }
                    _ = kill(process.processIdentifier, SIGKILL)
                }
            }
        }
    }
}

/// Runs the bench executable `name` with `arguments` asynchronously, without
/// holding a thread while the child runs.
///
/// stdout and stderr are written to files under `logs`, not to pipes: a child that
/// fills a pipe while the parent waits on the other one would block, and a file has
/// no such limit. The run is read back only after the child has exited.
///
/// - Parameters:
///   - name: the executable's file name, such as `ml-bench`.
///   - arguments: the command line after the program name.
///   - logs: a folder for the captured stdout and stderr; created when missing.
///   - environment: child environment overrides, used to keep FDC's writable
///     lattice table in the sandbox and never touch the user's real table.
///   - timeout: seconds to wait (60 by default) before sending SIGTERM. If the
///     child remains running five seconds later, sends SIGKILL. After termination,
///     the run throws a timeout error.
func runBench(_ name: String, _ arguments: [String], logs: URL,
              environment: [String: String] = [:],
              timeout: TimeInterval = 60) async throws -> BenchRun {
    let executable = try benchExecutable(name)
    try FileManager.default.createDirectory(at: logs, withIntermediateDirectories: true)
    let stdoutURL = logs.appendingPathComponent("\(name)-stdout.txt")
    let stderrURL = logs.appendingPathComponent("\(name)-stderr.txt")
    try Data().write(to: stdoutURL)
    try Data().write(to: stderrURL)
    let stdoutHandle = try FileHandle(forWritingTo: stdoutURL)
    let stderrHandle = try FileHandle(forWritingTo: stderrURL)
    defer {
        try? stdoutHandle.close()
        try? stderrHandle.close()
    }

    let process = Process()
    process.executableURL = executable
    process.arguments = arguments
    process.environment = ProcessInfo.processInfo.environment.merging(environment) { _, override in override }
    process.standardOutput = stdoutHandle
    process.standardError = stderrHandle
    let child = BenchProcess(process)
    let (reason, status) = try await withCheckedThrowingContinuation { continuation in
        child.start(continuation, timeout: timeout,
                    description: "\(name) \(arguments.joined(separator: " "))")
    }
    return BenchRun(
        terminationReason: reason,
        terminationStatus: status,
        stdout: try String(contentsOf: stdoutURL, encoding: .utf8),
        stderr: try String(contentsOf: stderrURL, encoding: .utf8))
}

/// This file is seven components below the repository root.
func repositoryRoot() -> URL {
    var root = URL(fileURLWithPath: #filePath)
    for _ in 0..<7 { root.deleteLastPathComponent() }
    return root
}

/// The vector folder the catalog bench reads, found from this file's location.
func canonicalVectorsDirectory() -> URL {
    repositoryRoot().appendingPathComponent(
        "docs/validation/substrate_math_performance/test-harness/vectors", isDirectory: true)
}

/// A fresh, empty folder under the system temp folder, for one test. Every `--out`
/// a test passes lives here, so no test writes into apps/moot-math-speedtest/results/.
struct Sandbox {
    let root: URL

    /// Creates the folder. Throws if the system temp folder cannot take it.
    init() throws {
        root = FileManager.default.temporaryDirectory
            .appendingPathComponent("bench-failure-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
    }

    /// The folder the captured stdout and stderr of this test's runs go to.
    var logs: URL { root.appendingPathComponent("logs", isDirectory: true) }

    /// The absolute path of `relative` under the sandbox, as a string to pass on a
    /// command line. The same string is what a bench must echo in its error text.
    func path(_ relative: String) -> String {
        root.appendingPathComponent(relative).path
    }

    /// Creates a regular file with `contents` at `relative`, with any missing parent
    /// folders. A file named like a folder is the way to make a path unwritable.
    func makeFile(_ relative: String, contents: String = "") throws {
        let url = root.appendingPathComponent(relative)
        try FileManager.default.createDirectory(
            at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try Data(contents.utf8).write(to: url)
    }

    /// Creates an empty folder at `relative`.
    func makeFolder(_ relative: String) throws {
        try FileManager.default.createDirectory(
            at: root.appendingPathComponent(relative, isDirectory: true),
            withIntermediateDirectories: true)
    }

    /// Deletes the sandbox and everything the test left in it.
    func remove() {
        try? FileManager.default.removeItem(at: root)
    }
}

/// Asserts that the run exited normally with `status`: `terminationReason` is
/// `.exit` and `terminationStatus` is `status`. A trap, a signal or an error that
/// escapes top-level code is a crash, and fails here whatever the status is.
func expectExit(_ run: BenchRun, _ status: Int32,
                sourceLocation: SourceLocation = #_sourceLocation) {
    #expect(run.terminationReason == .exit && run.terminationStatus == status,
            "expected exit \(status), got \(run.termination); stderr: \(run.stderr)",
            sourceLocation: sourceLocation)
}

/// Asserts that the run's stderr contains `text`.
func expectStderr(_ run: BenchRun, contains text: String,
                  sourceLocation: SourceLocation = #_sourceLocation) {
    #expect(run.stderr.contains(text),
            "stderr does not contain \"\(text)\"; stderr: \(run.stderr)",
            sourceLocation: sourceLocation)
}

/// Asserts that a file exists at `path`.
func expectWritten(_ path: String, sourceLocation: SourceLocation = #_sourceLocation) {
    #expect(FileManager.default.fileExists(atPath: path),
            "\(path) was not written",
            sourceLocation: sourceLocation)
}

/// Asserts that no file exists at `path`.
func expectNotWritten(_ path: String, sourceLocation: SourceLocation = #_sourceLocation) {
    #expect(!FileManager.default.fileExists(atPath: path),
            "\(path) was created",
            sourceLocation: sourceLocation)
}

/// The `kernel` key of every row in a bench report's `measurements` array, each
/// name once, in the order the rows first name it. Both stress-test and topk-bench
/// write every row of one kernel before the next kernel's rows, so this is the
/// order the run swept the kernels in.
///
/// Throws when the file is missing or is not JSON. A report without a
/// `measurements` array, or a row without a string `kernel`, fails the
/// `#require` and so the test.
///
/// - Parameter path: the report the run wrote.
func reportKernelNames(_ path: String,
                       sourceLocation: SourceLocation = #_sourceLocation) throws -> [String] {
    let data = try Data(contentsOf: URL(fileURLWithPath: path))
    let json = try JSONSerialization.jsonObject(with: data)
    let report = try #require(json as? [String: Any],
                              "\(path) is not a JSON object", sourceLocation: sourceLocation)
    let rows = try #require(report["measurements"] as? [[String: Any]],
                            "no measurements array in \(path)", sourceLocation: sourceLocation)
    var names: [String] = []
    for row in rows {
        let name = try #require(row["kernel"] as? String,
                                "row without a kernel key in \(path)",
                                sourceLocation: sourceLocation)
        if !names.contains(name) { names.append(name) }
    }
    return names
}

/// Asserts that the run exited 0, wrote `path`, and that the report's kernels are
/// `scalar` then `simd` and nothing else: the default sweep (SPEC C-3, S-31).
///
/// The pair is fixed rather than read from the registry: the Swift registry lists
/// `scalar` and `simd` on every build, so the default sweep is exactly those two. The order is checked too,
/// because the default keeps the registry's order.
func expectDefaultKernels(_ run: BenchRun, _ path: String,
                          sourceLocation: SourceLocation = #_sourceLocation) throws {
    expectExit(run, 0, sourceLocation: sourceLocation)
    try #require(FileManager.default.fileExists(atPath: path),
                 "\(path) was not written; stderr: \(run.stderr)",
                 sourceLocation: sourceLocation)
    let kernels = try reportKernelNames(path, sourceLocation: sourceLocation)
    #expect(kernels == ["scalar", "simd"],
            "default sweep wrote kernels \(kernels), expected [scalar, simd]",
            sourceLocation: sourceLocation)
}

/// Asserts that a `--kernel avx512` run skipped the kernel: it exited 0, printed
/// `skipLine` on stderr, never started an avx512 measurement, and wrote `path` with
/// no `avx512` cell and no cell at all, since avx512 was the only kernel requested.
///
/// The Swift port has no avx512 kernel: `PortableKernel.kernel(of: .avx512)`
/// (GeniusLocusReference, glref-swift-PortableKernel.swift) returns `ScalarKernel()`
/// on every architecture, with no `#if`, so the bench's kind check skips the kernel
/// on every host. The assertion is therefore unconditional on every host.
///
/// - Parameters:
///   - run: the finished run.
///   - path: the report the run wrote.
///   - skipLine: the stderr line the bench prints when the dispatcher returns a
///     kernel other than the one requested.
func expectAvx512Skipped(_ run: BenchRun, _ path: String, skipLine: String,
                         sourceLocation: SourceLocation = #_sourceLocation) throws {
    expectExit(run, 0, sourceLocation: sourceLocation)
    expectStderr(run, contains: skipLine, sourceLocation: sourceLocation)
    #expect(!run.stderr.contains("kernel=avx512"),
            "an avx512 measurement started; stderr: \(run.stderr)",
            sourceLocation: sourceLocation)
    try #require(FileManager.default.fileExists(atPath: path),
                 "\(path) was not written; stderr: \(run.stderr)",
                 sourceLocation: sourceLocation)
    let kernels = try reportKernelNames(path, sourceLocation: sourceLocation)
    #expect(!kernels.contains("avx512"),
            "--kernel avx512 wrote an avx512 cell: kernels \(kernels)",
            sourceLocation: sourceLocation)
    #expect(kernels.isEmpty,
            "--kernel avx512 wrote cells for kernels \(kernels), expected none",
            sourceLocation: sourceLocation)
}

/// The stderr line stress-test prints when it skips `--kernel avx512`
/// (Sources/StressTest/main.swift, the kind check in the kernel loop).
let stressAvx512SkipLine = "skipping avx512 (requested but dispatcher returned scalar)"

/// The stderr line topk-bench prints when it skips `--kernel avx512` under
/// `--metric hamming` (Sources/TopKBench/main.swift, the kind check in the kernel
/// loop).
let topkAvx512SkipLine = "skipping avx512 (dispatcher returned scalar)"
