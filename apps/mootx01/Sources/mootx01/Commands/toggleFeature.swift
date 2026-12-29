// toggleFeature.swift
//
// Set or clear a feature's environment variable for the daemon (launchd plist on macOS, features.env elsewhere).

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore

/// Set an environment variable (a `value` of "0" clears it) in the daemon's launchd plist and restart;
/// off macOS, write it to `~/.mootx01/features.env` without a restart.
func toggleFeature(envVar: String, value: String, label: String) async throws {
    let enabled = value != "0"
    let verb = enabled ? "Enabling" : "Disabling"
    print("\(verb) \(label)...")

    #if os(macOS)
    let home = FileManager.default.homeDirectoryForCurrentUser
    let plistURL = MootPaths.daemonPlistURL(homeDirectory: home)
    let plistPath = plistURL.path
    guard FileManager.default.fileExists(atPath: plistPath) else {
        print("  ✗ daemon plist not found at \(plistPath)")
        print("  Run `mootx01 install` first.")
        throw ExitCode.failure
    }

    guard var plist = NSDictionary(contentsOfFile: plistPath) as? [String: Any] else {
        print("  ✗ could not read plist")
        throw ExitCode.failure
    }

    var env = plist["EnvironmentVariables"] as? [String: String] ?? [:]
    if enabled {
        env[envVar] = value
    } else {
        env.removeValue(forKey: envVar)
    }
    plist["EnvironmentVariables"] = env

    let data = try PropertyListSerialization.data(
        fromPropertyList: plist, format: .xml, options: 0)
    try data.write(to: URL(fileURLWithPath: plistPath))

    // Restart the daemon so it picks up the new env. The restart goes through the
    // launchctl seam that `install` and `upgrade` use, so the home guard applies here too.
    if LaunchAgent.startDaemon(homeDirectory: home) {
        let status = enabled ? "enabled" : "disabled"
        print("  ✓ \(label) \(status) — daemon restarted")
    } else {
        print("  ✗ daemon restart failed")
        throw ExitCode.failure
    }

    #else
    // Linux/Windows: write to a config file instead of launchd plist.
    let home = FileManager.default.homeDirectoryForCurrentUser
    let configDir = home.appendingPathComponent(".mootx01").path
    let configPath = configDir + "/features.env"
    var lines: [String] = []
    if FileManager.default.fileExists(atPath: configPath),
       let content = try? String(contentsOfFile: configPath, encoding: .utf8) {
        lines = content.components(separatedBy: "\n").filter {
            !$0.hasPrefix("\(envVar)=")
        }
    }
    if enabled {
        lines.append("\(envVar)=\(value)")
    }
    let content = lines.joined(separator: "\n") + "\n"
    try? FileManager.default.createDirectory(
        atPath: configDir, withIntermediateDirectories: true)
    try content.write(toFile: configPath, atomically: true, encoding: .utf8)
    let status = enabled ? "enabled" : "disabled"
    print("  ✓ \(label) \(status)")
    print("  Restart the daemon for the change to take effect.")
    #endif
}
