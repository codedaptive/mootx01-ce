import Foundation
import Testing
@testable import VaultKit

@Suite("ResidentInboundLineageIDs")
struct ResidentInboundLineageIDsTests {
    private func ids(frontmatter: [String: String] = [:], mootID: UUID? = nil) -> Set<UUID> {
        ResidentInboundLineageIDs.ids(for: NoteIR(stableSourceKey: "", body: [Block(text: "body")],
                                                  frontmatter: frontmatter, mootID: mootID))
    }

    @Test func stableKeyFallbackIsAlwaysPresent() throws {
        let fallback = try #require(UUID(uuidString: "6c62272e-07bb-0142-62b8-21756295c58d"))
        #expect(ids() == [fallback])
    }

    @Test func noteIDWinsOverDifferentFrontmatterID() throws {
        let fallback = try #require(UUID(uuidString: "6c62272e-07bb-0142-62b8-21756295c58d"))
        let explicit = try #require(UUID(uuidString: "12345678-1234-1234-1234-123456789abc"))
        let result = ids(frontmatter: ["moot_id": "22345678-1234-1234-1234-123456789abc"], mootID: explicit)
        #expect(result == [fallback, explicit])
        #expect(result.count == 2)
    }

    @Test func frontmatterIDUsedWhenNoteIDAbsent() throws {
        let fallback = try #require(UUID(uuidString: "6c62272e-07bb-0142-62b8-21756295c58d"))
        let explicit = try #require(UUID(uuidString: "12345678-1234-1234-1234-123456789abc"))
        let result = ids(frontmatter: ["moot_id": "12345678-1234-1234-1234-123456789abc"])
        #expect(result == [fallback, explicit])
        #expect(result.count == 2)
    }

    @Test func emptyFrontmatterIDAddsNothing() throws {
        let fallback = try #require(UUID(uuidString: "6c62272e-07bb-0142-62b8-21756295c58d"))
        #expect(ids(frontmatter: ["moot_id": ""]) == [fallback])
    }

    @Test func invalidFrontmatterIDAddsNothing() throws {
        let fallback = try #require(UUID(uuidString: "6c62272e-07bb-0142-62b8-21756295c58d"))
        #expect(ids(frontmatter: ["moot_id": "not-a-uuid"]) == [fallback])
    }
}
