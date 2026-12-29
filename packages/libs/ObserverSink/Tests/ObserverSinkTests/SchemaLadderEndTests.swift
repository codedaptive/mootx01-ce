import Testing
import PersistenceKit
import ObserverSink
@testable import ObserverSinkSchemaMigrations

@Suite("Schema ladders end at their declared versions")
struct SchemaLadderEndTests {

    @Test func everyLadderEndsAtItsDeclaredVersion() {
        let ladder = StatsStoreLadder.declaration
        #expect(StatsStore.schema.migrations.isEmpty)
        #expect(ladder.migrations.map(\.fromVersion) == [1, 2, 3, 4, 5, 6])
        #expect(ladder.migrations.map(\.toVersion) == [2, 3, 4, 5, 6, 7])
        #expect(ladder.ladderEndsAtDeclaredVersion)
    }
}
