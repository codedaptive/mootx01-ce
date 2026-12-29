import Foundation

extension BinaryRunning {
    static func prepareChild(
        scratch: URL, extraEnvironment: [String: String]
    ) throws -> (environment: [String: String], capture: URL) {
        var environment = ProcessInfo.processInfo.environment.filter { !$0.key.hasPrefix("MOOTX01_") }
        environment["HOME"] = scratch.path
        environment["CFFIXED_USER_HOME"] = scratch.path
        environment["XDG_DATA_HOME"] = scratch.path
        environment.merge(extraEnvironment) { _, extra in extra }
        let capture = FileManager.default.temporaryDirectory
            .appendingPathComponent("aria-mcp-capture-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: capture, withIntermediateDirectories: false)
        do {
            try Data().write(to: capture.appendingPathComponent("stdout"))
            try Data().write(to: capture.appendingPathComponent("stderr"))
        } catch {
            try? FileManager.default.removeItem(at: capture)
            throw error
        }
        return (environment, capture)
    }
}
