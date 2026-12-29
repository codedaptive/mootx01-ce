import Foundation

public func runMootx01Binary(_ arguments: [String], environment: [String: String]? = nil) throws
    -> (status: Int32, stdout: String, stderr: String) {
    guard let directory = firstTestProductAncestor(where: {
        FileManager.default.isExecutableFile(atPath: $0.appendingPathComponent("mootx01").path)
    }) else { throw CocoaError(.fileNoSuchFile) }
    let process = Process()
    process.executableURL = directory.appendingPathComponent("mootx01")
    process.arguments = arguments
    if let environment { process.environment = environment }
    process.standardInput = FileHandle.nullDevice
    let stdout = Pipe(), stderr = Pipe()
    process.standardOutput = stdout
    process.standardError = stderr
    try process.run()
    let output = stdout.fileHandleForReading.readDataToEndOfFile()
    let errors = stderr.fileHandleForReading.readDataToEndOfFile()
    process.waitForExitByPollingIsRunning()
    return (process.terminationStatus, String(decoding: output, as: UTF8.self), String(decoding: errors, as: UTF8.self))
}
