import Foundation

/// The reading rules of a receipt beside a model (`ModelPackageReceipt`, and
/// any kit's own receipt that reads through `readBytes`):
/// at most `maximumBytes`, no symlink, strict JSON spelling, and integers that
/// are JSON integers. Rust twin: `model_runtime_kit::export_receipt`
/// (`FILE_NAME`, `MAXIMUM_BYTES`, `read_bytes`).
public enum ModelReceiptFile {
    /// The receipt's file name in a package directory, and the suffix of one
    /// beside an asset.
    public static let fileName = "export-receipt.json"

    /// A receipt is a few dozen bytes; anything past this is refused unread.
    public static let maximumBytes = 64 * 1024

    public static func readBytes(at url: URL) throws -> Data {
        switch read(at: url) {
        case .success(let data): data
        case .failure(.absent): throw ModelPackageReceiptError.unavailable("export receipt is missing beside the model")
        case .failure(.refused(let refusal)): throw refusal
        }
    }

    /// Strict JSON spelling, as serde reads it in the Rust twin:
    /// `JSONSerialization` alone also accepts a byte-order mark, UTF-16 and a
    /// trailing comma. UTF-8 only, no NUL byte, the first non-space byte `{`,
    /// and no `,` directly before `}` or `]` outside a string.
    public static func hasStrictSpelling(_ data: Data) -> Bool {
        guard String(data: data, encoding: .utf8) != nil, !data.contains(0) else { return false }
        let space: Set<UInt8> = [0x20, 0x09, 0x0A, 0x0D]
        guard data.first(where: { !space.contains($0) }) == UInt8(ascii: "{") else { return false }
        var inString = false, escaped = false
        var previous: UInt8 = 0
        for byte in data {
            if inString {
                if escaped { escaped = false } else if byte == UInt8(ascii: "\\") { escaped = true }
                else if byte == UInt8(ascii: "\"") { inString = false }
                continue
            }
            if space.contains(byte) { continue }
            if (byte == UInt8(ascii: "}") || byte == UInt8(ascii: "]")) && previous == UInt8(ascii: ",") { return false }
            if byte == UInt8(ascii: "\"") { inString = true }
            previous = byte
        }
        return true
    }

    /// A JSON integer within Int64 (a parsed `JSONSerialization` value), or
    /// nil for a fraction, an exponent, a string, a boolean or a value past
    /// Int64, the same rule as serde's integer types. A repeated key keeps its
    /// first value (`JSONSerialization`'s rule, which the Rust twin matches).
    public static func jsonInteger(_ value: Any?) -> Int64? {
        guard let number = value as? NSNumber,
              CFGetTypeID(number) != CFBooleanGetTypeID(),
              !CFNumberIsFloatType(number),
              // "Q" is an unsigned value past Int64.max; "q" and narrower are exact.
              String(cString: number.objCType) != "Q" else { return nil }
        return number.int64Value
    }
}
