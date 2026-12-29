import Testing
@testable import MootManager

@Suite struct TopologyDefaultViewTests {
    @Test func knownViews() {
        #expect(TopologyDefaultView.views == ["b", "a"])
        #expect(TopologyDefaultView.fallback == "b")
    }

    @Test(arguments: [
        ("b", true),
        ("B", false),
        ("a", true),
        ("A", false),
        ("", false),
        (" b", false),
        ("zz", false),
    ])
    func isKnown(id: String, known: Bool) {
        #expect(TopologyDefaultView.isKnown(id) == known)
    }

    @Test(arguments: [
        (String?.none, "b"),
        ("b", "b"),
        ("a", "a"),
        ("zz", "b"),
        ("A", "b"),
        ("B", "b"),
        ("", "b"),
    ] as [(String?, String)])
    func resolve(stored: String?, resolved: String) {
        #expect(TopologyDefaultView.resolve(stored) == resolved)
    }

    @Test func unknownViewErrorDescription() {
        #expect(String(describing: ManagerError.unknownTopologyView) == "unknown topology view")
    }
}
