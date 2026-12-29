import Foundation
import Testing

struct ToolsCallFrameRow: Sendable, CustomTestStringConvertible {
    let verb: String
    let argumentsJSON: String
    let expectedName: String
    var testDescription: String { verb }
}

let toolsCallFrameRows = [
    ToolsCallFrameRow(verb: "fact_search", argumentsJSON: #"{"query":"harbour"}"#, expectedName: "moot_fact_search"),
    ToolsCallFrameRow(verb: "dream", argumentsJSON: "{}", expectedName: "moot_dream"),
]

func toolsCallFrameObject(_ text: String) throws -> NSDictionary {
    try #require(JSONSerialization.jsonObject(with: Data(text.utf8)) as? NSDictionary)
}
