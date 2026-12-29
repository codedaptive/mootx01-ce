import Foundation
import ModelRuntimeKitTestSupport
import Testing

@Suite("LoRA validation receipt")
struct LoRAValidationReceiptTests {
    @Test(.serialized, arguments: [
        ("explicit.json", false, true),
        ("explicit.json", true, true),
        ("package/x.json", false, false),
        ("package/sub/x.json", false, false),
    ])
    func writeTo(_ path: String, _ setEnvironment: Bool, _ allowed: Bool) throws {
        let files = FileManager.default
        let root = files.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        let package = root.appendingPathComponent("package", isDirectory: true)
        try files.createDirectory(at: package.appendingPathComponent("sub"), withIntermediateDirectories: true)
        defer { try? files.removeItem(at: root) }
        let url = root.appendingPathComponent(path)
        let other = root.appendingPathComponent("other.json")
        let key = "MOOT_LORA_RECEIPT_PATH"
        let original = ProcessInfo.processInfo.environment[key]
        if setEnvironment { try #require(setenv(key, other.path, 1) == 0) }
        defer {
            if setEnvironment {
                if let original { setenv(key, original, 1) } else { unsetenv(key) }
            }
        }
        let receipt = ["port": "swift", "name": "example"]
        if allowed {
            let written = try ValidationReceipt.write(receipt, to: url, outside: package)
            #expect(written == url)
            #expect(files.fileExists(atPath: url.path))
            let decoded = try JSONDecoder().decode([String: String].self, from: Data(contentsOf: url))
            #expect(decoded == receipt)
        } else {
            #expect(throws: CocoaError.self) {
                try ValidationReceipt.write(receipt, to: url, outside: package)
            }
            #expect(!files.fileExists(atPath: url.path))
        }
        #expect(!files.fileExists(atPath: other.path))
    }
}
