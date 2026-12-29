import Foundation

extension FactFinderPackageConformanceTests {
    /// A finder export's `router/router_reference.json` (`KGF_ROUTER_REFERENCE`):
    /// per reference span and finder, each variant's probability per template
    /// for the span as a one-span record, and the lab router's send list.
    struct RouterReference: Decodable {
        struct Group: Decodable { let probabilities: [String: [String: Double]]; let send: [String] }
        struct Span: Decodable {
            let rowID: String, spanIndex: Int
            let groups: [String: Group]
            enum CodingKeys: String, CodingKey { case rowID = "row_id", spanIndex = "span_index", groups }
        }
        let spans: [Span]
    }

    static var routerReference: URL? {
        guard let path = ProcessInfo.processInfo.environment["KGF_ROUTER_REFERENCE"], !path.isEmpty else { return nil }
        return URL(fileURLWithPath: path)
    }
}
