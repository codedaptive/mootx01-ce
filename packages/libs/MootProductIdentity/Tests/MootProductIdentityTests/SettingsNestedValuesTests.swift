import Foundation
import Testing
@testable import MootProductIdentity

@Suite struct SettingsNestedValuesTests {
    private func object(_ text: String) throws -> [String: Any] {
        try #require(JSONSerialization.jsonObject(with: Data(text.utf8)) as? [String: Any])
    }

    @Test(arguments: [
        (#"{"a":{"keep":"1"},"z":"2"}"#, [(["a", "b", "c", "d"], "v")], #"{"a":{"keep":"1","b":{"c":{"d":"v"}}},"z":"2"}"#),
        (#"{"s":{"k":{"x":"1"},"j":"2"}}"#, [(["s", "k"], "v")], #"{"s":{"k":"v","j":"2"}}"#),
        (#"{"s":{"k":7}}"#, [(["s", "k"], "v")], #"{"s":{"k":"v"}}"#),
        (#"{}"#, [(["s", "a.b", "k"], "v")], #"{"s":{"a.b":{"k":"v"}}}"#),
        (#"{"s":{"p":{"x":"1"}}}"#, [(["s", "p", "k"], "v"), (["s", "q"], "w")], #"{"s":{"p":{"x":"1","k":"v"},"q":"w"}}"#),
    ])
    func set_at_paths_sets_values(root: String, pairs: [([String], String)], expected: String) throws {
        let merged = try MootProductIdentity.Settings.settingNestedValues(pairs.map { (path: $0.0, value: $0.1) }, in: object(root))
        #expect(NSDictionary(dictionary: merged) == NSDictionary(dictionary: try object(expected)))
    }

    @Test(arguments: [
        (#"{"s":"t"}"#, [(["s", "k"], "v")], "config.json s is not a JSON object"),
        (#"{"s":[1]}"#, [(["s", "k"], "v")], "config.json s is not a JSON object"),
        (#"{"s":null}"#, [(["s", "k"], "v")], "config.json s is not a JSON object"),
        (#"{"s":4}"#, [(["s", "k"], "v")], "config.json s is not a JSON object"),
        (#"{"s":{"p":"t"}}"#, [(["s", "p", "k"], "v")], "config.json s.p is not a JSON object"),
        (#"{"s":{"p":[1]}}"#, [(["s", "p", "k"], "v")], "config.json s.p is not a JSON object"),
        (#"{"s":{"p":null}}"#, [(["s", "p", "k"], "v")], "config.json s.p is not a JSON object"),
        (#"{"s":{"p":4}}"#, [(["s", "p", "k"], "v")], "config.json s.p is not a JSON object"),
        (#"{"s":{"p":{"q":"t"}}}"#, [(["s", "p", "q", "k"], "v")], "config.json s.p.q is not a JSON object"),
        (#"{"s":{"p":{"q":[1]}}}"#, [(["s", "p", "q", "k"], "v")], "config.json s.p.q is not a JSON object"),
        (#"{"s":{"p":{"q":null}}}"#, [(["s", "p", "q", "k"], "v")], "config.json s.p.q is not a JSON object"),
        (#"{"s":{"p":{"q":4}}}"#, [(["s", "p", "q", "k"], "v")], "config.json s.p.q is not a JSON object"),
        (#"{"s":"t"}"#, [(["s", "p", "q", "k"], "v")], "config.json s is not a JSON object"),
        (#"{"a":{"b":"x"}}"#, [(["n", "k"], "v"), (["a", "b", "c"], "w")], "config.json a.b is not a JSON object"),
        (#"{}"#, [(["s"], "v")], "config.json key path must name a section and a key"),
        (#"{"x":"s","y":"t"}"#, [(["x", "k"], "v"), (["y", "k"], "w")], "config.json x is not a JSON object"),
        (#"{"x":"s","y":"t"}"#, [(["y", "k"], "w"), (["x", "k"], "v")], "config.json y is not a JSON object"),
        (#"{"x":"s"}"#, [(["a"], "v"), (["x", "k"], "w")], "config.json key path must name a section and a key"),
        (#"{"x":"s"}"#, [(["x", "k"], "w"), (["a"], "v")], "config.json x is not a JSON object"),
        (#"{}"#, [([], "v")], "config.json key path must name a section and a key"),
    ])
    func set_at_paths_refuses(root: String, pairs: [([String], String)], reason: String) throws {
        let error = #expect(throws: MootProductIdentity.Settings.WriteError.self) {
            try MootProductIdentity.Settings.settingNestedValues(pairs.map { (path: $0.0, value: $0.1) }, in: object(root))
        }
        #expect(error?.reason == reason)
    }
}
