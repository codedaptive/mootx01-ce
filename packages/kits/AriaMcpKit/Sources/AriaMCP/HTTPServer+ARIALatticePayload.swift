// HTTPServer+ARIALatticePayload.swift

extension HTTPServer {
    struct ARIALatticePayload: Codable, Sendable {
        let addresses: [ARIALatticeAddress]
    }
}
