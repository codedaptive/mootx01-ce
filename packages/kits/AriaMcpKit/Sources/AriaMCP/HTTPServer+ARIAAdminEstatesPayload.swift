// HTTPServer+ARIAAdminEstatesPayload.swift

extension HTTPServer {
    struct ARIAAdminEstatesPayload: Codable, Sendable {
        let hosted: [ARIAAdminEstateEntry]
    }
}
