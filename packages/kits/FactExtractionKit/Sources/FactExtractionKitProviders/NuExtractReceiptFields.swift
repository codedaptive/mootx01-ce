import Foundation
import ModelRuntimeKit

/// The fields of a NuExtract export receipt, read leniently: each field is
/// read on its own and is nil when absent or invalid, and reading never
/// throws. Every field is nil when the receipt does not parse strictly
/// (`ModelReceiptFile.hasStrictSpelling`, a JSON object) or its
/// `schema_version` is not `NuExtractExportReceipt.schemaVersion`. The
/// receipt's precision is not read: a Tiny's precision comes from its
/// manifest entry, setting or `.aimodel` name.
public struct NuExtractReceiptFields: Sendable, Equatable {
    /// The receipt's `weights_id`, or nil unless it is a string that
    /// `ModelWeightsID.isValid` accepts.
    public let weightsID: String?
    /// The receipt's `prefill_tokens`, or nil unless it is a positive JSON
    /// integer within `Int`.
    public let prefillTokens: Int?
    /// The receipt's `measured_peak_bytes`, or nil unless it is a positive
    /// JSON integer within `Int64`.
    public let measuredPeakBytes: Int64?

    /// Read the fields from receipt bytes; never throws, an unreadable field
    /// is nil.
    public init(data: Data) {
        let parsed = ModelReceiptFile.hasStrictSpelling(data)
            ? (try? JSONSerialization.jsonObject(with: data)) as? [String: Any] : nil
        let root = parsed.flatMap {
            ModelReceiptFile.jsonInteger($0["schema_version"]) == Int64(NuExtractExportReceipt.schemaVersion) ? $0 : nil
        } ?? [:]
        weightsID = (root["weights_id"] as? String).flatMap { ModelWeightsID.isValid($0) ? $0 : nil }
        prefillTokens = ModelReceiptFile.jsonInteger(root["prefill_tokens"]).flatMap { $0 > 0 ? Int(exactly: $0) : nil }
        measuredPeakBytes = ModelReceiptFile.jsonInteger(root["measured_peak_bytes"]).flatMap { $0 > 0 ? $0 : nil }
    }
}
