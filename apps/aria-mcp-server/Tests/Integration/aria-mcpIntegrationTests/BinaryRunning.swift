// BinaryRunning.swift (integration)
//
// The runner this folder's suites share to start the built `aria-mcp`: a suite
// that conforms calls `Self.runBinary`, `Self.binaryPath` and `Self.makeScratch`.

import Foundation
import Darwin

/// What one `aria-mcp` run reported, read after the child exited or was killed.
struct BinaryRun {
    let completed: Bool
    let reason: Process.TerminationReason
    let status: Int32
    let isRunning: Bool
    let pidGone: Bool
    let stdout: String
    let stderr: String
}

/// A suite that runs the built `aria-mcp` binary.
protocol BinaryRunning {}

extension BinaryRunning {
    static func makeScratch() throws -> URL {
        let scratch = FileManager.default.temporaryDirectory
            .appendingPathComponent("aria-mcp-command-line-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: false)
        return scratch
    }

    static func snapshot(_ root: URL) throws -> (paths: Set<String>, files: [String: Data]) {
        let manager = FileManager.default
        let paths = try manager.subpathsOfDirectory(atPath: root.path).filter { path in
            !URL(fileURLWithPath: path).lastPathComponent.hasSuffix("-shm")
        }
        var files: [String: Data] = [:]
        for path in paths {
            let url = root.appendingPathComponent(path)
            let attributes = try manager.attributesOfItem(atPath: url.path)
            if attributes[.type] as? FileAttributeType == .typeRegular {
                files[path] = try Data(contentsOf: url)
            }
        }
        return (Set(paths), files)
    }

    static func runBinary(
        _ binary: String, arguments: [String], scratch: URL, stdin: String? = nil,
        extraEnvironment: [String: String] = [:], timeout: TimeInterval = 10
    ) throws -> BinaryRun {
        let (environment, capture) = try prepareChild(scratch: scratch, extraEnvironment: extraEnvironment)
        defer { try? FileManager.default.removeItem(at: capture) }
        let child = Process()
        child.executableURL = URL(fileURLWithPath: binary)
        child.arguments = arguments
        child.environment = environment
        child.currentDirectoryURL = scratch
        let inputPipe = stdin == nil ? nil : Pipe()
        if let inputPipe {
            child.standardInput = inputPipe
        } else {
            child.standardInput = FileHandle.nullDevice
        }
        let outputURL = capture.appendingPathComponent("stdout")
        let errorURL = capture.appendingPathComponent("stderr")
        let outputFile = try FileHandle(forWritingTo: outputURL)
        defer { try? outputFile.close() }
        let errorFile = try FileHandle(forWritingTo: errorURL)
        defer { try? errorFile.close() }
        child.standardOutput = outputFile
        child.standardError = errorFile
        let finished = DispatchSemaphore(value: 0)
        child.terminationHandler = { _ in finished.signal() }
        try child.run()
        defer {
            if child.isRunning {
                kill(child.processIdentifier, SIGKILL)
                while child.isRunning { usleep(10_000) }
            }
        }
        if let stdin, let inputPipe {
            try inputPipe.fileHandleForWriting.write(contentsOf: Data(stdin.utf8))
            try inputPipe.fileHandleForWriting.close()
        }
        let completed = finished.wait(timeout: .now() + timeout) == .success
        if !completed && child.isRunning {
            kill(child.processIdentifier, SIGKILL)
        }
        while child.isRunning { usleep(10_000) }
        return BinaryRun(completed: completed, reason: child.terminationReason,
                         status: child.terminationStatus, isRunning: child.isRunning,
                         pidGone: kill(child.processIdentifier, 0) == -1 && errno == ESRCH,
                         stdout: String(decoding: try Data(contentsOf: outputURL), as: UTF8.self),
                         stderr: String(decoding: try Data(contentsOf: errorURL), as: UTF8.self))
    }

    /// Finds the executable beside the test bundle or in this package's build directories.
    static func binaryPath() -> String? {
        for bundle in Bundle.allBundles where [
            "aria-mcpIntegrationTests.xctest", "aria-mcpTests.xctest", "aria-mcp-serverPackageTests.xctest",
        ].contains(bundle.bundleURL.lastPathComponent) {
            let candidate = bundle.bundleURL.deletingLastPathComponent().appendingPathComponent("aria-mcp").path
            if FileManager.default.isExecutableFile(atPath: candidate) { return candidate }
        }
        let package = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
        var newest: (path: String, modified: Date)?
        for config in ["debug", "release"] {
            let candidate = package.appendingPathComponent(".build/\(config)/aria-mcp")
            guard FileManager.default.isExecutableFile(atPath: candidate.path) else { continue }
            let modified = (try? candidate.resourceValues(forKeys: [.contentModificationDateKey]))?
                .contentModificationDate ?? .distantPast
            if newest == nil || modified > newest!.modified {
                newest = (candidate.path, modified)
            }
        }
        return newest?.path
    }
}
