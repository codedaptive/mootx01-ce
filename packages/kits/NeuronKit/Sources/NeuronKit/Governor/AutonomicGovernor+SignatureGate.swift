extension AutonomicGovernor {
    static func gateSignature(_ label: String, read: @Sendable () async throws -> String) async -> String? {
        do { return try await read() }
        catch {
            governorError("AutonomicGovernor: \(label) error: \(error)")
            return nil
        }
    }
}
