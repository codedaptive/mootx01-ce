import Darwin
import Foundation

private struct ServingFailure: LocalizedError {
    let message: String
    var errorDescription: String? { message }
}

extension BinaryRunning {
    static func freeLoopbackPort() throws -> UInt16 {
        let fd = socket(AF_INET, SOCK_STREAM, 0)
        guard fd >= 0 else { throw NSError(domain: NSPOSIXErrorDomain, code: Int(errno)) }
        defer { close(fd) }
        var address = sockaddr_in()
        address.sin_len = UInt8(MemoryLayout<sockaddr_in>.size)
        address.sin_family = sa_family_t(AF_INET)
        address.sin_addr = in_addr(s_addr: in_addr_t(INADDR_LOOPBACK).bigEndian)
        let length = socklen_t(MemoryLayout<sockaddr_in>.size)
        let bound = withUnsafePointer(to: &address) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { bind(fd, $0, length) }
        }
        guard bound == 0 else { throw NSError(domain: NSPOSIXErrorDomain, code: Int(errno)) }
        var resultLength = length
        let named = withUnsafeMutablePointer(to: &address) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { getsockname(fd, $0, &resultLength) }
        }
        guard named == 0 else { throw NSError(domain: NSPOSIXErrorDomain, code: Int(errno)) }
        return UInt16(bigEndian: address.sin_port)
    }

    static func spawnBinary(
        _ binary: String, arguments: [String], scratch: URL, extraEnvironment: [String: String]
    ) throws -> ServingBinary {
        let (environment, capture) = try prepareChild(scratch: scratch, extraEnvironment: extraEnvironment)
        do {
            let stdoutFile = try FileHandle(forWritingTo: capture.appendingPathComponent("stdout"))
            defer { try? stdoutFile.close() }
            let stderrFile = try FileHandle(forWritingTo: capture.appendingPathComponent("stderr"))
            defer { try? stderrFile.close() }
            let process = Process()
            process.executableURL = URL(fileURLWithPath: binary)
            process.arguments = arguments
            process.environment = environment
            process.currentDirectoryURL = scratch
            process.standardInput = FileHandle.nullDevice
            process.standardOutput = stdoutFile
            process.standardError = stderrFile
            try process.run()
            return ServingBinary(process: process, capture: capture)
        } catch {
            try? FileManager.default.removeItem(at: capture)
            throw error
        }
    }

    static func postJSON(_ body: String, port: UInt16, child: ServingBinary) async throws -> (Data, HTTPURLResponse) {
        let bound: TimeInterval = 30
        let deadline = Date().addingTimeInterval(bound)
        let configuration = URLSessionConfiguration.ephemeral
        configuration.timeoutIntervalForRequest = bound
        let session = URLSession(configuration: configuration)
        defer { session.invalidateAndCancel() }
        guard let url = URL(string: "http://127.0.0.1:\(port)/mcp") else {
            throw ServingFailure(message: "Invalid loopback URL for port \(port); stderr: \(child.stderr)")
        }
        var request = URLRequest(url: url)
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.setValue("close", forHTTPHeaderField: "Connection")
        request.httpBody = Data(body.utf8)
        while Date() < deadline && child.process.isRunning {
            do {
                let (data, response) = try await session.data(for: request)
                guard let http = response as? HTTPURLResponse else {
                    throw ServingFailure(message: "Non-HTTP response; stderr: \(child.stderr)")
                }
                return (data, http)
            } catch let error as URLError where error.code == .cannotConnectToHost {
                try await Task.sleep(nanoseconds: 100_000_000)
            } catch {
                throw ServingFailure(message: "HTTP POST failed: \(error); stderr: \(child.stderr)")
            }
        }
        throw ServingFailure(message: "HTTP listener did not answer before the deadline or child exit; stderr: \(child.stderr)")
    }
}
