import FactExtractionKit
import Foundation

extension NuExtractReceiptFields {
    /// The receipt at `url`, read once with `NuExtractExportReceipt.readBytes(at:)`:
    /// its bytes and the fields read from them. The bytes are returned so the
    /// caller hashes the same bytes it parsed.
    ///
    /// - Returns: nil when the receipt is missing or unreadable
    ///   (`FactExtractionError.unavailable`).
    /// - Throws: `FactExtractionError.invalidRequest` for a symlink, another
    ///   file type or an oversized file.
    public static func read(at url: URL) throws -> (bytes: Data, fields: NuExtractReceiptFields)? {
        let bytes: Data
        do { bytes = try NuExtractExportReceipt.readBytes(at: url) }
        catch FactExtractionError.unavailable { return nil }
        return (bytes, NuExtractReceiptFields(data: bytes))
    }
}
