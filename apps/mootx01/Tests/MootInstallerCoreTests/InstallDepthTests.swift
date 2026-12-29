// InstallDepthTests.swift
//
// Tests the integration-depth feature (§4.4): --mode parsing, the embedded
// install bundle, the per-host ceiling (plugin → skills fallback), and that
// skills/plugin payloads land where the install-map says.
// This file holds the suite and its sandbox helpers; the tests live in
// InstallDepthTests+<topic>.swift beside it.

import Testing
import Foundation
@testable import MootInstallerCore

@Suite("InstallDepth")
struct InstallDepthTests {

    // MARK: - sandbox helpers

    func sandbox() -> URL {
        let url = FileManager.default.temporaryDirectory
            .appendingPathComponent("mootx01-depth-\(UUID().uuidString)", isDirectory: true)
        try? FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        return url
    }

    func cleanup(_ url: URL) {
        try? FileManager.default.removeItem(at: url)
    }
}
