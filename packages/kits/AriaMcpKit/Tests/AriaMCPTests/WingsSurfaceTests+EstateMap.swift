// WingsSurfaceTests+EstateMap.swift: `moot_estate_map` lists the default wings and
// counts hint drawers as normal room entries.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension WingsSurfaceTests {

    // MARK: - 2. estate_map shows hint drawers as normal room entries

    /// `moot_estate_map` must show the "Agentic Memory" wing with its hint drawer
    /// counted as a normal room entry (AI_Charter_Hint: 1). No inline "charter: <text>"
    /// special rendering — hint drawers are normal drawers.
    @Test func estateMapSurfacesAgenticMemoryWithHintDrawerCount() async throws {
        let (dispatcher, kit, handle) = try await makeProvisionedDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let result = try await dispatcher.dispatch(
            name: "moot_estate_map", arguments: .object([:]))
        // v2 estate_map stores data in structuredContent; estateMapText extracts it.
        let output = estateMapText(of: result)

        #expect(output.contains("Agentic Memory/"),
            "estate_map must show Agentic Memory wing; got:\n\(output)")
        #expect(output.contains("AI_Charter_Hint"),
            "estate_map must show AI_Charter_Hint room as a normal count entry; got:\n\(output)")
    }

    /// All seven default wings must appear in `moot_estate_map` output.
    @Test func estateMapSurfacesAllSevenDefaultWings() async throws {
        let (dispatcher, kit, handle) = try await makeProvisionedDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let result = try await dispatcher.dispatch(
            name: "moot_estate_map", arguments: .object([:]))
        // v2 estate_map stores data in structuredContent; estateMapText extracts it.
        let output = estateMapText(of: result)

        let expectedWings = ["Agentic Memory", "User Canon", "Source Corpus",
                              "Personal", "Professional", "Projects", "Temp"]
        for wing in expectedWings {
            #expect(output.contains("\(wing)/"),
                "estate_map must show \(wing) wing; got:\n\(output)")
        }
    }

    /// Hint drawers (AI_Charter_Hint room) must appear as a normal room count line
    /// under each wing, not as inline "charter: <text>" and not as "_charter: N".
    @Test func estateMapShowsHintDrawerAsNormalRoomCount() async throws {
        let (dispatcher, kit, handle) = try await makeProvisionedDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let result = try await dispatcher.dispatch(
            name: "moot_estate_map", arguments: .object([:]))
        // v2 estate_map stores data in structuredContent; estateMapText extracts it.
        let output = estateMapText(of: result)

        // AI_Charter_Hint must appear as a room count line (e.g. "    AI_Charter_Hint: 1"),
        // not as an inline "charter: <text>" rendering.
        #expect(output.contains("AI_Charter_Hint:"),
            "hint drawer must appear as 'AI_Charter_Hint: N' count line, not inline charter text; got:\n\(output)")
        #expect(!output.contains("charter: "),
            "estate_map must not contain inline 'charter: <text>' rendering; got:\n\(output)")
    }

    /// The `_charter` room name must not appear in estate_map output at all —
    /// neither as a count line nor as inline charter text.
    @Test func estateMapDoesNotReferenceOldCharterRoomName() async throws {
        let (dispatcher, kit, handle) = try await makeProvisionedDispatcher()
        defer { Task { try? await kit.close(handle) } }

        let result = try await dispatcher.dispatch(
            name: "moot_estate_map", arguments: .object([:]))
        let output = text(of: result)

        #expect(!output.contains("_charter"),
            "estate_map must not reference old _charter room name; got:\n\(output)")
    }
}
