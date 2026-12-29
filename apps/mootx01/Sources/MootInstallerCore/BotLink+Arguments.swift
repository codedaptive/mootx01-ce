// BotLink+Arguments.swift
//
// Parses `--args` JSON and `--key value` pairs into tool arguments.

import Foundation

extension BotLink {
    /// Parse a `--args` JSON string into a dictionary.
    ///
    /// Strict: the value must decode as a JSON OBJECT (nested objects and
    /// arrays welcome — this is exactly what the `--key value` parser
    /// cannot express). Non-object JSON (array, scalar) and malformed JSON
    /// both return `nil`; the command layer exits 64 (usage).
    ///
    /// - Parameter s: the raw `--args` argument.
    /// - Returns: the decoded object, or `nil` when invalid.
    public static func parseArgsJSON(_ s: String) -> [String: Any]? {
        guard let data = s.data(using: .utf8),
              let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            return nil
        }
        return obj
    }

    /// Parse `["--key", "value", …]` pairs — the query parser's semantics
    /// (shared here so `query` and `botlink call` decode identically):
    /// values that parse as JSON integers or booleans are decoded as such,
    /// everything else stays a string; a bare `--` separator is skipped;
    /// non-`--` positional tokens are skipped; a trailing `--flag` with no
    /// value becomes `true`.
    ///
    /// - Parameter args: the raw remaining argv tokens.
    /// - Returns: the decoded key/value dictionary.
    public static func parseKVArguments(_ args: [String]) -> [String: Any] {
        var result: [String: Any] = [:]
        var i = 0
        while i < args.count {
            let arg = args[i]
            guard arg.hasPrefix("--") else { i += 1; continue }
            let key = String(arg.dropFirst(2))
            // Skip a bare "--" separator (bash-style option terminator).
            // Without this guard, dropFirst(2) produces an empty key that
            // inserts result[""] = true, polluting the argument dictionary.
            guard !key.isEmpty else { i += 1; continue }
            if i + 1 < args.count && !args[i + 1].hasPrefix("--") {
                result[key] = decodeValue(args[i + 1])
                i += 2
            } else {
                // Flag-style argument: treat as true.
                result[key] = true
                i += 1
            }
        }
        return result
    }

    private static func decodeValue(_ s: String) -> Any {
        if let i = Int(s) { return i }
        if s == "true" { return true }
        if s == "false" { return false }
        return s
    }

    /// Overlay `--key value` pairs onto a `--args` base object. The KV pair
    /// wins on key collision (`--args` is the base, `--key` is the
    /// override).
    ///
    /// - Parameters:
    ///   - base: the decoded `--args` object.
    ///   - overlay: the decoded `--key value` pairs.
    /// - Returns: the merged argument object.
    public static func overlayArguments(
        base: [String: Any], overlay: [String: Any]
    ) -> [String: Any] {
        var merged = base
        for (k, v) in overlay { merged[k] = v }
        return merged
    }
}
