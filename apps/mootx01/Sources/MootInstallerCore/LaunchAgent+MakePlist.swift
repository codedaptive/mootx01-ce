// LaunchAgent+MakePlist.swift
//
// Generates a LaunchAgent property list. Pure, so the plist contract is
// unit-testable without launchd.

import Foundation

extension LaunchAgent {
    /// Generate the LaunchAgent property list XML for the moot-mgr resident
    /// host.
    ///
    /// - `RunAtLoad` + `KeepAlive` start it immediately and keep it up across
    ///   crashes and logout/login.
    /// - `ProcessType = Interactive`: the daemon serves LIVE user requests
    ///   (MCP tool calls from Claude Desktop/Code) and its encode pipeline is
    ///   designed to "drain hard on the performance cores". Not `Background`:
    ///   that makes launchd clamp the WHOLE process to the efficiency cores
    ///   with throttled I/O, and no task-level priority can escape a
    ///   process-level clamp, so tool responses would starve past Claude
    ///   Desktop's ~4-minute client timeout.
    /// - stdout/stderr are captured to the logs dir so a failed launch is
    ///   diagnosable after the fact.
    ///
    /// Path values are XML-escaped so a home directory containing `&`/`<`/`>`
    /// cannot corrupt the plist.
    ///
    /// - Parameters:
    ///   - label: launchd job label (also the plist `Label`).
    ///   - programArguments: the binary path + args (e.g. `[binary, "serve"]`).
    ///   - stdoutPath: file the job's stdout is appended to.
    ///   - stderrPath: file the job's stderr is appended to.
    ///   - environmentVariables: optional `EnvironmentVariables` dict — the
    ///     resident mootx01 daemon needs this (MOOTX01_HTTP_PORT etc.); the
    ///     moot-mgr agent passes none. Emitted in sorted order so the plist is
    ///     deterministic (testable).
    ///   - runAtLoad: launchd `RunAtLoad`. Defaults true. The daemon-bundle plist passes false: the
    ///     DISABLED-install variant, registered but never auto-started.
    ///   - keepAlive: launchd `KeepAlive`. Defaults true; the bundle plist
    ///     passes false so a manual start of the not-yet-activated resident
    ///     mode cannot make launchd thrash on its refusal exit.
    /// - Returns: the complete plist XML document.
    public static func makePlist(
        label: String,
        programArguments: [String],
        stdoutPath: String,
        stderrPath: String,
        environmentVariables: [String: String] = [:],
        runAtLoad: Bool = true,
        keepAlive: Bool = true
    ) -> String {
        // Assembled line-by-line (not a single multi-line literal) so the
        // optional EnvironmentVariables block can't trip Swift's multi-line-string
        // indentation rules.
        var lines: [String] = [
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>",
            "<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">",
            "<plist version=\"1.0\">",
            "<dict>",
            "    <key>Label</key>",
            "    <string>\(xmlEscape(label))</string>",
            "    <key>ProgramArguments</key>",
            "    <array>",
        ]
        for arg in programArguments {
            lines.append("        <string>\(xmlEscape(arg))</string>")
        }
        lines.append("    </array>")
        if !environmentVariables.isEmpty {
            lines.append("    <key>EnvironmentVariables</key>")
            lines.append("    <dict>")
            for (key, value) in environmentVariables.sorted(by: { $0.key < $1.key }) {
                lines.append("        <key>\(xmlEscape(key))</key>")
                lines.append("        <string>\(xmlEscape(value))</string>")
            }
            lines.append("    </dict>")
        }
        lines.append(contentsOf: [
            "    <key>RunAtLoad</key>",
            runAtLoad ? "    <true/>" : "    <false/>",
            "    <key>KeepAlive</key>",
            keepAlive ? "    <true/>" : "    <false/>",
            "    <key>ProcessType</key>",
            "    <string>Interactive</string>",
            "    <key>StandardOutPath</key>",
            "    <string>\(xmlEscape(stdoutPath))</string>",
            "    <key>StandardErrorPath</key>",
            "    <string>\(xmlEscape(stderrPath))</string>",
            "</dict>",
            "</plist>",
        ])
        return lines.joined(separator: "\n")
    }

    /// Minimal XML text-content escaping for plist string values.
    static func xmlEscape(_ s: String) -> String {
        s.replacingOccurrences(of: "&", with: "&amp;")
            .replacingOccurrences(of: "<", with: "&lt;")
            .replacingOccurrences(of: ">", with: "&gt;")
    }
}
