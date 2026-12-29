// Core09InstallerTestsSupport.swift
// MootInstallerCoreTests
//
// The temp-home helper the CORE-09 installer suites share
// (InstallDaemonBundleEnabledTests, AssessDaemonBundleInstallationTests,
// Core09UninstallReportTests).

import Foundation

// MARK: - Helpers

func makeTempHome() throws -> URL {
    let base = URL(fileURLWithPath: NSTemporaryDirectory(), isDirectory: true)
        .appendingPathComponent("core09-test-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: base, withIntermediateDirectories: true)
    return base
}
