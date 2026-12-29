import Foundation
import Testing
import ConvergenceKit
import PersistenceKit

@Suite struct SyncRowIdentityPredicateTests {
    @Test func payload_predicate_unchanged_for_uuid_spellings() throws {
        let key = try #require(UUID(uuidString: "ABCDEF12-3456-7890-ABCD-EF1234567890"))
        let values: [TypedValue] = [
            .uuid(key), .text(key.uuidString), .text(key.uuidString.lowercased()),
            .text("aBcDeF12-3456-7890-AbCd-eF1234567890")
        ]
        for value in values {
            let predicate = SyncRowIdentity.predicate(table: "items", column: "id", rowKey: key, primaryKey: value)
            guard case .in(let column, let members) = predicate else {
                Issue.record("expected an in predicate")
                continue
            }
            #expect(column == Column(table: "items", name: "id"))
            #expect(members == [.uuid(key), .text(key.uuidString), .text(key.uuidString.lowercased())])
        }
    }

    @Test func payload_predicate_appends_non_uuid_text() {
        let key = RowKeyDerivation.deterministicRowKey(from: "alpha")
        let predicate = SyncRowIdentity.predicate(table: "items", column: "id", rowKey: key, primaryKey: .text("alpha"))
        guard case .in(let column, let members) = predicate else {
            Issue.record("expected an in predicate")
            return
        }
        #expect(column == Column(table: "items", name: "id"))
        #expect(members == [.uuid(key), .text(key.uuidString), .text(key.uuidString.lowercased()), .text("alpha")])
    }
}
