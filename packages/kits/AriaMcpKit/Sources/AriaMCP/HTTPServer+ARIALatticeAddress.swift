// HTTPServer+ARIALatticeAddress.swift

extension HTTPServer {
    /// One active lattice address (UDC/MDCC code) and the number of live
    /// drawers anchored to it. Sorted by count descending in the response.
    ///
    /// Content-safety: only the classification code (a compact decimal string)
    /// and a count cross this surface — no drawer text or rung content.
    struct ARIALatticeAddress: Codable, Sendable {
        let code: String
        let count: Int
    }
}
