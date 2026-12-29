import OSLog

extension PalacePump {
    // MARK: - Drift gate

    /// Run the drift gate: call `tools/list`, parse the live tools, diff
    /// against the expected manifest. Throws ``PalacePumpError/driftDetected``
    /// with a precise finding list if the surface moved. Call this before any
    /// write — the pump's ``run(estate:kit:scope:now:)`` does so automatically.
    public func checkDrift() async throws {
        let toolsJSON = try await client.listTools()
        let live = try PalaceLiveTool.parse(toolsListJSON: toolsJSON)
        let findings = PalaceDriftDetector.diff(live: live)
        if !findings.isEmpty {
            Self.log.error("MemPalace tool drift detected: \(findings.map(\.description).joined(separator: "; "), privacy: .public)")
            throw PalacePumpError.driftDetected(findings)
        }
    }
}
