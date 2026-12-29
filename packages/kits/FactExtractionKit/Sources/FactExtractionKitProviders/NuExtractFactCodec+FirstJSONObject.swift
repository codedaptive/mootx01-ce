extension NuExtractFactCodec {
    /// The first complete JSON object in `text`, the stop rule of a Tiny
    /// generation (FACTEXTRACTIONKIT_SPEC § The stop rule): from its first `{`
    /// to the brace that closes it, braces inside strings (with their escapes)
    /// not counted; nil when no object closes. Walks Unicode scalars, as JSON
    /// is defined over them, so a quote followed by a combining mark is still
    /// a quote. Rust twin: `candle_nuextract::first_json_object`.
    static func firstJSONObject(in text: String) -> String? {
        let scalars = text.unicodeScalars
        guard let start = scalars.firstIndex(of: "{") else { return nil }
        var depth = 0
        var inString = false
        var escaped = false
        var cursor = start
        while cursor < scalars.endIndex {
            let scalar = scalars[cursor]
            if inString {
                if escaped {
                    escaped = false
                } else if scalar == "\\" {
                    escaped = true
                } else if scalar == "\"" {
                    inString = false
                }
            } else {
                switch scalar {
                case "\"": inString = true
                case "{": depth += 1
                case "}":
                    depth -= 1
                    if depth == 0 {
                        return String(String.UnicodeScalarView(scalars[start...cursor]))
                    }
                default: break
                }
            }
            cursor = scalars.index(after: cursor)
        }
        return nil
    }
}
