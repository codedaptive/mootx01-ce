#if canImport(Darwin)
import Darwin
import Foundation
import Testing
@testable import ModelRuntimeKit

@Suite struct ModelPackageReceiptReadTests {
    @Test("readBytesIfPresent answers nothing only when the receipt is absent", arguments: [
        ("absent", nil, nil),
        ("present", Data("receipt".utf8), nil),
        ("not-directory", nil, nil),
        ("fifo", nil, .tampered("export receipt is not a regular file within the size bound")),
        ("symlink", nil, .tampered("export receipt is not a regular file within the size bound")),
        ("permission", nil, .unavailable("export receipt could not be opened")),
        ("oversized", nil, .tampered("export receipt is not a regular file within the size bound")),
        ("socket", nil, .tampered("export receipt is not a regular file within the size bound")),
    ] as [(String, Data?, ModelPackageReceiptError?)])
    func readBytesIfPresentAnswersNothingOnlyWhenAbsent(caseName: String, expected: Data?, error: ModelPackageReceiptError?) throws {
        let root = URL(fileURLWithPath: "/tmp/rcpt-\(UUID().uuidString.prefix(8))")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        let file = root.appendingPathComponent("file")
        let receipt = root.appendingPathComponent("export-receipt.json")
        var socketFD: Int32 = -1
        defer {
            if socketFD >= 0 { Darwin.close(socketFD) }
            try? FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: receipt.path)
            try? FileManager.default.removeItem(at: root)
        }
        try Data("receipt".utf8).write(to: file)
        switch caseName {
        case "present", "permission":
            try Data("receipt".utf8).write(to: receipt)
            if caseName == "permission" {
                try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: receipt.path)
            }
        case "fifo":
            let result = Darwin.mkfifo(receipt.path, 0o600)
            try #require(result == 0)
        case "symlink":
            try FileManager.default.createSymbolicLink(at: receipt, withDestinationURL: file)
        case "oversized":
            try Data(repeating: 0x20, count: 64 * 1024 + 1).write(to: receipt)
        case "socket":
            socketFD = Darwin.socket(AF_UNIX, SOCK_STREAM, 0)
            try #require(socketFD >= 0)
            var address = sockaddr_un()
            address.sun_len = UInt8(MemoryLayout<sockaddr_un>.size)
            address.sun_family = sa_family_t(AF_UNIX)
            withUnsafeMutableBytes(of: &address.sun_path) { bytes in
                bytes.copyBytes(from: receipt.path.utf8CString.map { UInt8(bitPattern: $0) })
            }
            let result = withUnsafePointer(to: &address) { pointer in
                pointer.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                    Darwin.bind(socketFD, $0, socklen_t(MemoryLayout<sockaddr_un>.size))
                }
            }
            try #require(result == 0)
        default: break
        }
        let url = caseName == "not-directory" ? file.appendingPathComponent("export-receipt.json") : receipt
        if let error {
            #expect(throws: error) { try ModelReceiptFile.readBytesIfPresent(at: url) }
        } else {
            #expect(try ModelReceiptFile.readBytesIfPresent(at: url) == expected)
        }
    }
}
#endif
