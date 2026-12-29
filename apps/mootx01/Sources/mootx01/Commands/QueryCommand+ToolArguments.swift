// QueryCommand+ToolArguments.swift
//
// Parsing `--key value` tool arguments and decoding each value.

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore
import MootEstateOpen

extension QueryCommand {
    // MARK: - Argument parsing

    /// Parse `["--key", "value", "--key2", "value2"]` into the tool-call
    /// arguments. Pinned by `Tests/Fixtures/query_tool_arguments.json`.
    ///
    /// - A leading bare `--` is skipped (bash-style option terminator).
    /// - A bare `--` anywhere else is an error (it would be an empty key).
    /// - A token without the `--` prefix where a key is expected is an error.
    /// - Flag-style: `--key` followed by another `--` token or the end sets
    ///   `key = true`.
    /// - A value is decoded as JSON when it parses (fragments allowed:
    ///   numbers, booleans, null, arrays, objects, quoted strings), else it is
    ///   kept as the string.
    ///
    /// - Throws: `ValidationError` naming the offending token.
    static func toolArguments(_ args: [String]) throws -> [String: Any] {
        var result: [String: Any] = [:]
        var i = args.first == "--" ? 1 : 0
        while i < args.count {
            let arg = args[i]
            guard arg.hasPrefix("--") else {
                throw ValidationError("mootx01 query: expected '--key value' pairs, got '\(arg)'.")
            }
            let key = String(arg.dropFirst(2))
            guard !key.isEmpty else {
                throw ValidationError("mootx01 query: bare '--' is only valid as the leading separator.")
            }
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

    /// A value as JSON when it parses as one, else the raw string.
    static func decodeValue(_ raw: String) -> Any {
        if let data = raw.data(using: .utf8),
           let value = try? JSONSerialization.jsonObject(with: data, options: [.fragmentsAllowed]) {
            return value
        }
        return raw
    }
}
