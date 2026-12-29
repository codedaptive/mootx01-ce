#if os(macOS)
import Darwin
import Foundation
import Testing

enum DescriptorProbe {
    static func openCount() throws -> Int {
        try FileManager.default.contentsOfDirectory(atPath: "/dev/fd").count
    }

    static func refersToSameFile(_ fd: Int32, as original: stat) -> Bool {
        var current = stat()
        return fstat(fd, &current) == 0 && current.st_dev == original.st_dev && current.st_ino == original.st_ino
    }

    static func openPayloads() throws -> [String] {
        try FileManager.default.contentsOfDirectory(atPath: "/dev/fd").compactMap { entry -> String? in
            guard let fd = Int32(entry) else { return nil }
            var path = [CChar](repeating: 0, count: Int(MAXPATHLEN))
            guard fcntl(fd, F_GETPATH, &path) != -1 else { return nil }
            let value = String(cString: path)
            return isPayload(URL(fileURLWithPath: value).lastPathComponent) ? value : nil
        }
    }

    static func measure(_ name: String, _ run: (Int) async throws -> Void) async throws {
        try await run(-1)
        let beforeTotal = try openCount()
        let beforePayloads = try openPayloads()
        for index in 0..<50 { try await run(index) }
        let afterTotal = try openCount()
        let afterPayloads = try openPayloads()
        let totalGrowth = afterTotal - beforeTotal
        let payloadGrowth = afterPayloads.count - beforePayloads.count
        let newPaths = Array(Set(afterPayloads).subtracting(beforePayloads).sorted().prefix(3))
        let message = "\(name): fds \(beforeTotal)->\(afterTotal) (growth=\(totalGrowth)), payload fds "
            + "\(beforePayloads.count)->\(afterPayloads.count) (growth=\(payloadGrowth)), new payload paths=\(newPaths)"
        print(message)
        #expect(totalGrowth < 20, "\(message)")
        #expect(payloadGrowth < 20, "\(message)")
    }

    private static func isPayload(_ name: String) -> Bool {
        name.hasPrefix("payload") && name.hasSuffix(".bin")
    }
}
#endif
