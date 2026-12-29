import FactExtractionKit
import Foundation
import ModelRuntimeKit

/// The export receipt a NuExtract package carries beside its engine file
/// (`export-receipt.json` beside the Core AI `.aimodel` directory, or beside
/// candle's `model.gguf`). The export writes it; the product reads it and
/// never substitutes a constant for it.
///
/// - `prefillTokens`: the one prefill shape the engine runs. Core AI keeps a
///   compiled program for every input shape it sees and never releases it
///   (16 shapes from 128 to 2,048 tokens held 6,262 MiB; one 1,024-token shape
///   stays flat, 1,210 to 1,532 MiB through this engine on the 4-bit stand-in),
///   so the engine pads every prompt to exactly this
///   shape and refuses a longer one with `needsSubdivision`.
/// - `measuredPeakBytes`: the process peak measured at export for this engine
///   at that shape. It is the package's admission charge.
/// - `precision`: the weight precision of a Core AI asset (`q4`, `q8`).
///   Absent in a candle receipt, whose precision is read from the GGUF header.
/// - `weightsID` (`weights_id`, optional): the checkpoint the weights were
///   exported from, `<name>@<sha256>` (`ModelWeightsID`).
///   When present it is the package descriptor's `checkpointRevision`;
///   `mootx01 models install` requires it and requires it to equal the models
///   manifest's. A malformed value is refused.
///
/// The precision is declared by the export and not verified against the
/// asset's weights; it selects nothing at load and feeds the package identity.
///
/// Rust twin: `fact_extraction_kit_providers::nu_extract_export_receipt::NuExtractExportReceipt`.
public struct NuExtractExportReceipt: Sendable, Equatable {
    /// The receipt's file name, beside the engine file it describes.
    public static let fileName = ModelReceiptFile.fileName
    /// The only receipt layout this product reads.
    public static let schemaVersion = 1

    public let precision: String?
    public let weightsID: String?
    public let prefillTokens: Int
    public let measuredPeakBytes: Int64

    /// The receipt location for an engine file or directory: its sibling.
    public static func url(beside engineURL: URL) -> URL {
        engineURL.standardizedFileURL.deletingLastPathComponent()
            .appendingPathComponent(fileName, isDirectory: false)
    }

    public static func readBytes(at url: URL) throws -> Data {
        do { return try ModelReceiptFile.readBytes(at: url) } catch let failure as ModelPackageReceiptError {
            switch failure {
            case .unavailable(let message): throw FactExtractionError.unavailable("NuExtract \(message)")
            case .invalid(let message): throw FactExtractionError.invalidRequest("NuExtract \(message)")
            case .tampered(let message): throw FactExtractionError.invalidRequest("NuExtract receipt tampered: \(message)")
            }
        }
    }

    /// Read and validate the receipt beside `engineURL` (`readBytes`, then
    /// `init(data:)`).
    public init(beside engineURL: URL) throws {
        try self.init(data: try Self.readBytes(at: Self.url(beside: engineURL)))
    }

    /// Parse and validate receipt bytes. Unknown keys are ignored; a repeated
    /// key keeps its first value (`JSONSerialization`'s rule, which the Rust
    /// twin matches). Integers must be JSON integers: a fraction, an exponent
    /// (`1024.0`, `1e3`), a string, a boolean, a negative number or a value
    /// past Int64 is refused, the same rule as serde's integer types.
    public init(data: Data) throws {
        func invalid(_ reason: String) -> FactExtractionError {
            .invalidRequest("NuExtract export receipt \(reason)")
        }
        guard ModelReceiptFile.hasStrictSpelling(data),
              let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            throw invalid("does not parse")
        }
        func integer(_ name: String) -> Int64? { ModelReceiptFile.jsonInteger(root[name]) }
        guard integer("schema_version") == Int64(Self.schemaVersion) else {
            throw invalid("schema is unsupported")
        }
        switch root["precision"] {
        case nil, is NSNull: precision = nil
        case let text as String where !text.isEmpty: precision = text
        default: throw invalid("holds an empty or nonpositive value")
        }
        switch root["weights_id"] {
        case nil, is NSNull: weightsID = nil
        case let text as String where ModelWeightsID.isValid(text): weightsID = text
        default: throw invalid("holds an invalid weights_id")
        }
        guard let prefill = integer("prefill_tokens"), prefill > 0, prefill <= Int64(Int.max),
              let peak = integer("measured_peak_bytes"), peak > 0 else {
            throw invalid("holds an empty or nonpositive value")
        }
        prefillTokens = Int(prefill)
        measuredPeakBytes = peak
    }
}
