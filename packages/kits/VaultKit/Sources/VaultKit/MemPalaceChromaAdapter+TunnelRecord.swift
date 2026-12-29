// MemPalaceChromaAdapter.TunnelRecord — one `tunnels.json` record, decoded.

extension MemPalaceChromaAdapter {

    /// One tunnel record as MemPalace `palace_graph.py` writes it.
    struct TunnelRecord: Decodable {
        struct Endpoint: Decodable {
            let wing: String
            let room: String
        }
        let id: String
        let source: Endpoint
        let target: Endpoint
        let label: String?
        let created_at: String?
    }
}
