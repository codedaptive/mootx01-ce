import Foundation

extension BridgeServer {
    /// Write confirmation (SPEC § 5 B-6): true when a secondary backend's reply to a mirrored
    /// write proves the write was stored. The caller passes the secondary's own
    /// `resultFormat`, so after a swap each backend is confirmed in its own form. Exposed as
    /// `static` for unit testing.
    ///
    /// Runs only after `isFailedToolResponse` has passed, so the reply is a JSON-RPC success
    /// with no `error` member and no `result.isError`. A reply with no text item fails under
    /// either form.
    ///
    /// - `mootText`: the first text item must begin `filed memory ` (exact, lowercase, one
    ///   space) followed by a UUID in 8-4-4-4-12 hex form, either case. Anything after the 36
    ///   UUID characters is not read.
    /// - `jsonObjects`: the first text item must parse as one strict JSON object. When
    ///   `idKey` is set, that object must hold a non-empty string under `idKey`. When `idKey`
    ///   is absent, the parse alone confirms. `contentKey` is not read.
    ///
    /// The first text item is the first `result.content` element that is a `text` item
    /// holding a string `text`. Other elements are skipped, and the search continues past
    /// them. This matches the Rust port's `find_map`, so the two ports read the same item.
    ///
    /// The reply is parsed with `StrictJSONScan`, which refuses what serde_json refuses. That
    /// keeps the two ports' verdicts equal on the same bytes; the Rust side is `confirms_write`
    /// in `rust/src/bridge/confirms_write.rs`.
    static func confirmsWrite(_ reply: Data, format: ResultFormat) -> Bool {
        guard let parsed = try? StrictJSONScan.decode(reply),
              let text = firstTextItem(in: parsed) else {
            return false
        }
        switch format {
        case .mootText:
            return isMootxWriteText(text)
        case .jsonObjects(let idKey, _):
            // The strict parse is the whole test. Text that is not exactly one JSON value,
            // such as a trailing fragment after the object, is not a confirmed write.
            guard let object = try? StrictJSONScan.decode(Data(text.utf8)),
                  let fields = object.objectValue else {
                return false
            }
            guard let idKey else { return true }
            guard let id = fields[idKey]?.stringValue else { return false }
            return !id.isEmpty
        }
    }

    /// Length of a canonical UUID string: 32 hex digits and four hyphens. The mootText rule
    /// reads exactly this many bytes after the prefix and nothing further.
    private static let uuidLength = 36

    /// The text of the first `result.content` element that is a `text` item holding a
    /// string `text`. Returns nil when no such element exists.
    private static func firstTextItem(in reply: JSONValue) -> String? {
        guard let content = reply["result"]?["content"]?.arrayValue else { return nil }
        for item in content {
            guard item["type"]?.stringValue == "text",
                  let text = item["text"]?.stringValue else {
                continue
            }
            return text
        }
        return nil
    }

    /// True when `text` begins `filed memory <UUID>`: the exact lowercase prefix with one
    /// space, then a UUID. Works on UTF-8 bytes, so the 36-byte window is a fixed count even
    /// when multi-byte characters follow the prefix. A non-ASCII byte inside the window fails
    /// the UUID check.
    private static func isMootxWriteText(_ text: String) -> Bool {
        let prefix = Array("filed memory ".utf8)
        let bytes = Array(text.utf8)
        guard bytes.starts(with: prefix), bytes.count >= prefix.count + uuidLength else {
            return false
        }
        return isUUIDBytes(bytes[prefix.count..<(prefix.count + uuidLength)])
    }

    /// True when `bytes` is exactly a UUID in 8-4-4-4-12 hex form, in either case. Hyphens
    /// sit at offsets 8, 13, 18 and 23. Every other byte must be an ASCII hex digit.
    private static func isUUIDBytes(_ bytes: ArraySlice<UInt8>) -> Bool {
        guard bytes.count == uuidLength else { return false }
        for (offset, byte) in bytes.enumerated() {
            switch offset {
            case 8, 13, 18, 23:
                if byte != UInt8(ascii: "-") { return false }
            default:
                if !isHexDigitByte(byte) { return false }
            }
        }
        return true
    }

    /// True for an ASCII hex digit in either case. The byte range check is the whole test:
    /// a non-ASCII byte is above 0x7F and so never matches.
    private static func isHexDigitByte(_ byte: UInt8) -> Bool {
        (0x30...0x39).contains(byte) || (0x41...0x46).contains(byte) || (0x61...0x66).contains(byte)
    }
}
