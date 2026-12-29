// Installer+TOMLServerEntry.swift
//
// Extracts the server entry from TOML text for ownership classification.

import Foundation

extension Installer {
    /// Which table of the server entry a scanned line belongs to.
    private enum TOMLEntrySection { case outside, main, env }

    /// Extract the `[mcp_servers.<serverName>]` table (plus a
    /// `[mcp_servers.<serverName>.env]` child table, if present) from TOML
    /// text into the `[String: Any]` shape `MCPEntryClassifier.classify(entry:)`
    /// consumes: `url`/`command` as String, `args` as [String], `env` as
    /// [String: Any].
    ///
    /// Line-based, matching Installer's other TOML handling (the
    /// dependency-free installer carries no TOML parser). Deliberately
    /// CONSERVATIVE: returns nil when the table is absent — and, crucially,
    /// when ANY of its lines cannot be parsed with confidence (an
    /// unrecognised child subtable, a malformed value, a multi-line
    /// construct, a non-string args element). Callers treat nil as "not
    /// classifiable" and retain the entry, so a parse failure can never
    /// cause a removal — the fail-safe direction.
    static func tomlServerEntry(in text: String, serverName: String) -> [String: Any]? {
        let header = "[mcp_servers.\(serverName)]"
        let envHeader = "[mcp_servers.\(serverName).env]"
        let childPrefix = "[mcp_servers.\(serverName)."
        var entry: [String: Any] = [:]
        var env: [String: Any]?
        var found = false
        var section: TOMLEntrySection = .outside

        // CRLF is one Swift Character: split on the LF substring and trim its CR
        // before recognizing headers or passing values to the TOML string parsers.
        for rawLine in text.components(separatedBy: "\n") {
            let line = rawLine.trimmingCharacters(in: .whitespacesAndNewlines)
            if line.hasPrefix("[") {
                if line == header {
                    section = .main
                    found = true
                } else if line == envHeader {
                    section = .env
                    if env == nil { env = [:] }
                } else if line.hasPrefix(childPrefix) {
                    // A child subtable this extractor does not model — the
                    // entry has structure we cannot classify. Bail to nil.
                    return nil
                } else {
                    section = .outside
                }
                continue
            }
            guard section != .outside else { continue }
            if line.isEmpty || line.hasPrefix("#") { continue }
            guard let eq = line.firstIndex(of: "=") else { return nil }
            let key = line[..<eq].trimmingCharacters(in: .whitespaces)
            let rawValue = String(line[line.index(after: eq)...])
                .trimmingCharacters(in: .whitespaces)
            guard !key.isEmpty else { return nil }

            switch section {
            case .env:
                guard let value = parseTOMLString(rawValue) else { return nil }
                env?[key] = value
            case .main:
                switch key {
                case "url", "command":
                    guard let value = parseTOMLString(rawValue) else { return nil }
                    entry[key] = value
                case "args":
                    // Strict [String]: a non-string element would make the
                    // classifier's `args as? [String]` cast fail and silently
                    // skip the `--db` override check — so it fails here instead.
                    guard let value = parseTOMLStringArray(rawValue) else { return nil }
                    entry[key] = value
                case "env":
                    guard let value = parseTOMLInlineStringTable(rawValue) else { return nil }
                    env = (env ?? [:]).merging(value) { _, new in new }
                default:
                    // A key the classifier does not consult (e.g.
                    // startup_timeout). Kept raw so the entry is complete;
                    // classification only reads url/command/args/env.
                    entry[key] = rawValue
                }
            case .outside:
                break
            }
        }
        guard found else { return nil }
        if let env { entry["env"] = env }
        return entry
    }
}
