// cleanupSandbox.swift
//
// MootInstallerCoreTests: removes a test's sandbox directory. Shared by the suites
// in this folder that clean up a sandbox.

import Foundation

func cleanupSandbox(_ url: URL) {
    try? FileManager.default.removeItem(at: url)
}
