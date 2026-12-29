import Foundation
import Testing
@testable import mootx01

@Test(arguments: toolsCallFrameRows)
private func toolsCallFrame(_ row: ToolsCallFrameRow) throws {
    let arguments = try #require(JSONSerialization.jsonObject(with: Data(row.argumentsJSON.utf8)) as? [String: Any])
    let frame = try toolsCallFrameObject(QueryCommand.toolsCallFrame(verb: row.verb, arguments: arguments))
    let params = try #require(frame["params"] as? NSDictionary)

    #expect(frame["method"] as? String == "tools/call")
    #expect(frame["id"] as? Int == 2)
    #expect(params["name"] as? String == row.expectedName)
    #expect(params["arguments"] as? NSDictionary == (try toolsCallFrameObject(row.argumentsJSON)))
}
