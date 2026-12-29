import Testing
@testable import mootx01

@Suite("Upgrade ladder hop objects")
struct UpgradeLadderHopObjectsTests {
    @Test
    func ladderHopObjectsListsHopsAboveV23() {
        #expect(
            UpgradeCommand.ladderHopObjects(from: 23)
                == "idx_drawers_span_debt, idx_kg_facts_vector_debt, idx_kg_facts_vector_holders dropped; snapshot_registry physical_time, logical_count, node_id"
        )
    }

    @Test
    func ladderHopObjectsListsHopsInLadderOrderFromV22() {
        #expect(
            UpgradeCommand.ladderHopObjects(from: 22)
                == "eventTime NOT NULL, idx_drawers_eventTime; idx_drawers_span_debt, idx_kg_facts_vector_debt, idx_kg_facts_vector_holders dropped; snapshot_registry physical_time, logical_count, node_id"
        )
    }

    @Test
    func ladderHopObjectsListsTheV25HopFromV24() {
        #expect(
            UpgradeCommand.ladderHopObjects(from: 24)
                == "snapshot_registry physical_time, logical_count, node_id"
        )
        #expect(UpgradeCommand.ladderHopObjects(from: 25) == "")
    }
}
