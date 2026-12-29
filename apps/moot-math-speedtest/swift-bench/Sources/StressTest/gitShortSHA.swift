// StressTest/gitShortSHA.swift
//
// The short commit hash recorded in the stress-test report.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference

func gitShortSHA() -> String {
    let task = Process()
    task.executableURL = URL(fileURLWithPath: "/usr/bin/env")
    task.arguments = ["git", "rev-parse", "--short", "HEAD"]
    let pipe = Pipe()
    task.standardOutput = pipe
    task.standardError = Pipe()
    do { try task.run(); task.waitUntilExit() } catch { return "unknown" }
    guard task.terminationStatus == 0 else { return "unknown" }
    let data = pipe.fileHandleForReading.readDataToEndOfFile()
    guard let s = String(data: data, encoding: .utf8) else { return "unknown" }
    let trimmed = s.trimmingCharacters(in: .whitespacesAndNewlines)
    return trimmed.isEmpty ? "unknown" : trimmed
}
