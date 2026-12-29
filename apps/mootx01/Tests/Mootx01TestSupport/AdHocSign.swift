import Foundation

private struct AdHocSignFailed: Error {
    let status: Int32
    let stderr: String
}

public func adHocSign(_ binary: URL) throws {
    let codesign = Process()
    codesign.executableURL = URL(fileURLWithPath: "/usr/bin/codesign")
    codesign.arguments = ["-s", "-", "--force", binary.path]
    let stderrPipe = Pipe()
    codesign.standardError = stderrPipe
    try codesign.run()
    let stderrData = stderrPipe.fileHandleForReading.readDataToEndOfFile()
    codesign.waitForExitByPollingIsRunning()
    guard codesign.terminationStatus == 0 else {
        throw AdHocSignFailed(
            status: codesign.terminationStatus,
            stderr: String(decoding: stderrData, as: UTF8.self)
        )
    }
}
