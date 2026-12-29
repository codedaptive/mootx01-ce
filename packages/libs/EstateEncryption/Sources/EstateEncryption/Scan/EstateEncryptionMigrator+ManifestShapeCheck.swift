import Foundation

extension EstateEncryptionMigrator {
    /// Refuse, before SQLite reads it, a manifest on which SQLite 3.39 and 3.53
    /// were measured to disagree: one with a member name holding
    /// an escape sequence (3.39 does not match `$.encryption` against the
    /// decoded name, 3.53 does), one holding the escape `\u0000` in any string
    /// (3.39 stops decoding that string there and reads `"encrypted\u0000"` as
    /// encrypted, 3.53 keeps the NUL and reads it as not encrypted), or one
    /// nested deeper than `estateManifestMaxDepth`. The `\u0000` test is on the
    /// escape in the text: the bytes `\\u0000` (an escaped backslash, then
    /// the text `u0000`) pass. The scan tracks only strings and brackets, so it
    /// runs on bytes that may not be valid JSON; such bytes either pass here and
    /// read false in SQLite, or are refused here. Refusing is the fail-closed
    /// side: the create stops rather than taking an unreadable manifest as "not
    /// encrypted". The same scan as the Rust port's `manifest_shape_check`, with
    /// the same texts.
    static func manifestShapeCheck(_ json: Data) throws {
        var depth = 0
        var inString = false
        var afterBackslash = false
        var stringHasEscape = false
        // True from the close of a string holding an escape until the next
        // byte that is not JSON whitespace; a `:` then makes that string a
        // member name.
        var escapedStringJustClosed = false
        // The `\u0000` test reads the four bytes after a `u`, so the scan
        // indexes an array copy: a Data slice keeps its original indices.
        let bytes = [UInt8](json)
        for (index, byte) in bytes.enumerated() {
            if inString {
                if afterBackslash {
                    afterBackslash = false
                    // The `\u0000` escape inside a string: 3.39 stops decoding the
                    // string at it and 3.53 keeps the NUL, so the SQLite release
                    // linked would change the reading. Refused whatever the string
                    // holds.
                    if byte == UInt8(ascii: "u"), index + 4 < bytes.count,
                       bytes[(index + 1)...(index + 4)].elementsEqual("0000".utf8) {
                        throw ManifestUnreadable(
                            detail: "check \(estateManifestName): a string holds the escape \\u0000")
                    }
                } else if byte == UInt8(ascii: "\\") {
                    afterBackslash = true
                    stringHasEscape = true
                } else if byte == UInt8(ascii: "\"") {
                    inString = false
                    escapedStringJustClosed = stringHasEscape
                }
                continue
            }
            switch byte {
            case 0x20, 0x09, 0x0A, 0x0D:
                continue
            case UInt8(ascii: ":") where escapedStringJustClosed:
                throw ManifestUnreadable(
                    detail: "check \(estateManifestName): a member name holds an escape sequence")
            case UInt8(ascii: "\""):
                inString = true
                stringHasEscape = false
            case UInt8(ascii: "{"), UInt8(ascii: "["):
                depth += 1
                if depth > estateManifestMaxDepth {
                    throw ManifestUnreadable(detail: "check \(estateManifestName): the JSON nests "
                        + "deeper than \(estateManifestMaxDepth) levels")
                }
            case UInt8(ascii: "}"), UInt8(ascii: "]"):
                depth = max(depth - 1, 0)
            default:
                break
            }
            escapedStringJustClosed = false
        }
    }
}
