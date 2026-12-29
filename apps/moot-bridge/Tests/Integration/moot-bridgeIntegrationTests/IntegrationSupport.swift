import Darwin
import Foundation

func bridgeBinaryPath() -> String? {
    if let testBundle = Bundle.allBundles.first(where: {
        $0.bundleURL.lastPathComponent == "moot-bridgeIntegrationTests.xctest"
    }) {
        let candidate = testBundle.bundleURL.deletingLastPathComponent()
            .appendingPathComponent("moot-bridge").path
        if FileManager.default.isExecutableFile(atPath: candidate) {
            return candidate
        }
    }
    let pkgRoot = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .deletingLastPathComponent()
        .deletingLastPathComponent()
    return newestExecutable(among: ["debug", "release"].map { config in
        pkgRoot.appendingPathComponent(".build/\(config)/moot-bridge").path
    })
}

private func newestExecutable(among candidates: [String]) -> String? {
    let manager = FileManager.default
    var newest: (path: String, modified: Date)?
    for path in candidates {
        guard manager.isExecutableFile(atPath: path),
              let attributes = try? manager.attributesOfItem(atPath: path),
              let modified = attributes[.modificationDate] as? Date else { continue }
        if let current = newest,
           modified < current.modified || (modified == current.modified && path >= current.path) {
            continue
        }
        newest = (path, modified)
    }
    return newest?.path
}

func waitForExit(_ process: Process, within timeout: Duration) async throws -> Bool {
    let clock = ContinuousClock()
    let deadline = clock.now.advanced(by: timeout)
    do {
        while process.isRunning, clock.now < deadline {
            try await Task.sleep(for: .milliseconds(10))
        }
        guard process.isRunning else { return true }

        process.terminate()
        let killDeadline = clock.now.advanced(by: .milliseconds(250))
        while process.isRunning, clock.now < killDeadline {
            try await Task.sleep(for: .milliseconds(10))
        }
        if process.isRunning { kill(process.processIdentifier, SIGKILL) }
        while process.isRunning {
            try? await Task.sleep(for: .milliseconds(10))
        }
        return false
    } catch {
        if process.isRunning { kill(process.processIdentifier, SIGKILL) }
        while process.isRunning { usleep(10_000) }
        throw error
    }
}

func config(stubScript: String) -> String {
    """
    {
      "backendA": {
        "name": "stubA",
        "command": "/usr/bin/awk -f '\(stubScript)'",
        "verbMap": {
          "write": "stub_write",
          "query": "stub_query",
          "constantArgs": {},
          "resultFormat": { "kind": "mootText" }
        }
      },
      "backendB": {
        "name": "stubB",
        "command": "/usr/bin/awk -f '\(stubScript)'",
        "verbMap": {
          "write": "stub_write",
          "query": "stub_query",
          "constantArgs": {},
          "resultFormat": { "kind": "mootText" }
        }
      },
      "primary": "stubA"
    }
    """
}

let stubProgram = #"""
{
    if (match($0, /"id"[ ]*:[ ]*[0-9]+/)) {
        id_text = substr($0, RSTART, RLENGTH)
        sub(/^"id"[ ]*:[ ]*/, "", id_text)
        printf "{\"jsonrpc\":\"2.0\",\"id\":%s,\"result\":{\"tools\":[]}}\n", id_text
    }
    fflush()
}
"""#
