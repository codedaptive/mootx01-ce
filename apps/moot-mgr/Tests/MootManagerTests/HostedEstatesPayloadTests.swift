import Foundation
import Testing
@testable import MootManager

@Suite struct HostedEstatesPayloadTests {
    private let listing = Data(#"{"hosted":[{"estateUUID":"estate-1","estateName":"Home","kind":"personal","backend":"sqlite","mountState":"mounted","dutyState":"running"},{"estateUUID":"estate-2","estateName":"Work","kind":"shared","backend":"postgres","mountState":"frozen","dutyState":"stopped"}]}"#.utf8)

    @Test func preservesOrderFieldsAndDefault() throws {
        let payload = try #require(HostedEstatesPayload(result: listing))
        #expect(payload.estates.count == 2)
        let first = try #require(payload.estates.first)
        #expect(first.estateUUID == "estate-1")
        #expect(first.estateName == "Home")
        #expect(first.kind == "personal")
        #expect(first.backend == "sqlite")
        #expect(first.mountState == "mounted")
        #expect(first.dutyState == "running")
        #expect(first.isDefault == true)
        let second = try #require(payload.estates.last)
        #expect(second.estateUUID == "estate-2")
        #expect(second.estateName == "Work")
        #expect(second.kind == "shared")
        #expect(second.backend == "postgres")
        #expect(second.mountState == "frozen")
        #expect(second.dutyState == "stopped")
        #expect(second.isDefault == false)
    }

    @Test func emptyHostedIsAnEmptyPayload() throws {
        let payload = try #require(HostedEstatesPayload(result: Data(#"{"hosted":[]}"#.utf8)))
        #expect(payload.estates.isEmpty)
    }

    @Test(arguments: [
        #"{}"#,
        #"{"hosted":[{"estateUUID":"estate-1","estateName":"Home","kind":"personal","backend":"sqlite","mountState":"mounted"}]}"#,
        #"{"hosted":[{"estateUUID":7,"estateName":"Home","kind":"personal","backend":"sqlite","mountState":"mounted","dutyState":"running"}]}"#,
        #"[]"#,
        #"{"hosted":{}}"#,
        #"{"hosted":[1]}"#
    ]) func invalidResultIsRejected(json: String) {
        #expect(HostedEstatesPayload(result: Data(json.utf8)) == nil)
    }

    @Test func encodedPayloadHasOnlyContractKeys() throws {
        let payload = try #require(HostedEstatesPayload(result: listing))
        let data = try JSONEncoder().encode(payload)
        let object = try #require(JSONSerialization.jsonObject(with: data) as? [String: Any])
        #expect(Set(object.keys) == ["estates"])
        let entries = try #require(object["estates"] as? [[String: Any]])
        #expect(entries.count == 2)
        for entry in entries {
            #expect(Set(entry.keys) == ["estateUUID", "estateName", "kind", "backend", "mountState", "dutyState", "isDefault"])
        }
    }
}
