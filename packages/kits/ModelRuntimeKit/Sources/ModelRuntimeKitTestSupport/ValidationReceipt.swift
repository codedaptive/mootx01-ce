import Foundation

public enum ValidationReceipt {
    public static func destination(environment: [String: String], temporaryDirectory: URL, defaultName: String,
                                   variable: String = "MOOT_LORA_RECEIPT_PATH") -> URL {
        guard let path = environment[variable], !path.isEmpty else {
            return temporaryDirectory.appendingPathComponent(defaultName, isDirectory: false)
        }
        return URL(fileURLWithPath: path, isDirectory: false)
    }

    public static func write(_ receipt: [String: Any], defaultName: String, outside package: URL) throws -> URL {
        try write(receipt, to: destination(environment: ProcessInfo.processInfo.environment,
            temporaryDirectory: FileManager.default.temporaryDirectory, defaultName: defaultName), outside: package)
    }
}
