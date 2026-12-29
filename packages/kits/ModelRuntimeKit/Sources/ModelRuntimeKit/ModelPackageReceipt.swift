import Foundation

public struct ModelPackageReceipt: Sendable, Equatable {
    /// The receipt's file name in the package or member directory.
    public static let fileName = ModelReceiptFile.fileName
    /// The only receipt layout this product reads.
    public static let schemaVersion = 1

    /// The package's admission charge, `measured_peak_bytes`.
    public let measuredPeakBytes: Int64

    /// The receipt location for a package or member directory.
    public static func url(in directory: URL) -> URL {
        directory.appendingPathComponent(fileName)
    }

    public static func url(beside asset: URL) -> URL? {
        let path = asset.relativePath
        let components = path.split(separator: "/", omittingEmptySubsequences: true)
        guard path.hasPrefix("/"), let name = components.last,
              !components.contains(where: { $0 == ".." || $0 == "." }) else { return nil }
        return URL(fileURLWithPath: path).deletingLastPathComponent()
            .appendingPathComponent(ModelReceiptFile.name(beside: String(name)))
    }

    /// Read and validate the receipt in `directory`.
    ///
    /// - Throws: `ModelReceiptFile.readBytes`'s errors, then `init(data:)`'s.
    public init(in directory: URL) throws {
        try self.init(data: ModelReceiptFile.readBytes(at: Self.url(in: directory)))
    }

    /// Parse and validate receipt bytes.
    ///
    /// - Throws: `ModelPackageReceiptError.invalid` naming the fault.
    public init(data: Data) throws {
        func invalid(_ reason: String) -> ModelPackageReceiptError {
            .invalid("model package receipt \(reason)")
        }
        guard ModelReceiptFile.hasStrictSpelling(data),
              let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            throw invalid("does not parse")
        }
        guard ModelReceiptFile.jsonInteger(root["schema_version"]) == Int64(Self.schemaVersion) else {
            throw invalid("schema is unsupported")
        }
        guard let peak = ModelReceiptFile.jsonInteger(root["measured_peak_bytes"]), peak > 0 else {
            throw invalid("holds an empty or nonpositive value")
        }
        measuredPeakBytes = peak
    }
}
