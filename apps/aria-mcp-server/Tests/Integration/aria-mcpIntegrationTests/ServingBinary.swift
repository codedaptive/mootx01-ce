import Darwin
import Foundation

struct ServingBinary {
    let process: Process
    let capture: URL

    var stderr: String {
        let data = (try? Data(contentsOf: capture.appendingPathComponent("stderr"))) ?? Data()
        return String(decoding: data, as: UTF8.self)
    }

    func stop() {
        if process.isRunning {
            kill(process.processIdentifier, SIGKILL)
            while process.isRunning { usleep(10_000) }
        }
        try? FileManager.default.removeItem(at: capture)
    }
}
