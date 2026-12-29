import FactExtractionKit
import Testing

struct FinderRoutingRuleTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let name: String
        var mode = FactRouterThresholdMode.bins
        var labBytes: [String: [String: UInt8]] = [:]
        var productBytes: [String: [String: UInt8]] = [:]
        let labSend: [String]
        let productSend: [String]
        let expected: FinderRoutingRule.Verdict
        var testDescription: String { name }
    }

    static let rows: [Row] = [
        Row(name: "identical", labSend: ["alpha", "beta"], productSend: ["alpha", "beta"],
            expected: .init(passes: true, clause: "identical", differingVotes: 0, beyondOneByte: 0, unpaired: [])),
        Row(name: "order only", labSend: ["alpha", "beta"], productSend: ["beta", "alpha"],
            expected: .init(passes: true, clause: "same set", differingVotes: 0, beyondOneByte: 0, unpaired: [])),
        Row(name: "a differing vote one byte each side of its cut",
            labBytes: ["plain": ["alpha": 101]], productBytes: ["plain": ["alpha": 99]],
            labSend: ["alpha"], productSend: [],
            expected: .init(passes: true, clause: "votes within 1 byte", differingVotes: 1, beyondOneByte: 0,
                            unpaired: [])),
        Row(name: "a differing vote 3 bytes off",
            labBytes: ["plain": ["alpha": 103]], productBytes: ["plain": ["alpha": 99]],
            labSend: ["alpha"], productSend: [],
            expected: .init(passes: false, clause: "votes beyond 1 byte", differingVotes: 1, beyondOneByte: 1,
                            unpaired: [])),
        Row(name: "a far-off differing vote on an alternative of a template both sides sent",
            labBytes: ["plain": ["alpha": 101, "beta": 200], "alt": ["beta": 150]],
            productBytes: ["plain": ["alpha": 99, "beta": 200], "alt": ["beta": 50]],
            labSend: ["alpha", "beta"], productSend: ["beta"],
            expected: .init(passes: false, clause: "votes beyond 1 byte", differingVotes: 2, beyondOneByte: 1,
                            unpaired: [])),
        Row(name: "one-side-only templates in one bin with sorts within 1",
            labBytes: ["plain": ["alpha": 121, "beta": 119]], productBytes: ["plain": ["alpha": 119, "beta": 120]],
            labSend: ["alpha"], productSend: ["beta"],
            expected: .init(passes: true, clause: "paired", differingVotes: 0, beyondOneByte: 0, unpaired: [])),
        Row(name: "one-side-only templates with sorts 5 apart",
            labBytes: ["plain": ["alpha": 125, "beta": 119]], productBytes: ["plain": ["alpha": 119, "beta": 120]],
            labSend: ["alpha"], productSend: ["beta"],
            expected: .init(passes: false, clause: "unpaired", differingVotes: 0, beyondOneByte: 0,
                            unpaired: ["alpha", "beta"])),
        Row(name: "curves mode", mode: .curves, labSend: ["alpha"], productSend: ["beta"],
            expected: .init(passes: false, clause: "not bins", differingVotes: 0, beyondOneByte: 0, unpaired: [])),
    ]

    @Test("a record passes the routing rule by its first clause that holds", arguments: rows)
    func judge(row: Row) throws {
        let cuts: [String: UInt8] = ["alpha": 100, "beta": 100, "gamma": 100]
        let group = try FactRouterGroup(templates: ["alpha", "beta", "gamma"], variants: ["plain", "alt"],
                                        trusted: ["alpha": "plain", "beta": "plain", "gamma": "plain"],
                                        cutBytes: ["plain": cuts, "alt": cuts], curves: nil)
        #expect(FinderRoutingRule.judge(group: group, mode: row.mode, labBytes: row.labBytes,
                                        productBytes: row.productBytes, labSend: row.labSend,
                                        productSend: row.productSend) == row.expected)
    }
}
