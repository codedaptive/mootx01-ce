import Foundation
import Testing
import MootProductIdentity
import MootProductIdentityTestSupport

@Suite struct WriteNestedValuesTests {
    private func json(_ data: Data) throws -> NSDictionary? {
        try JSONSerialization.jsonObject(with: data) as? NSDictionary
    }

    @Test func write_nested_values_nested_set() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let file = dir.appendingPathComponent("config.json")
        try Data(#"{"recall_compression":{"profiles":{"fast":{"ort_library":"/old","threads":"2"}},"other":"x"},"daemon":{"stats_store":"/s"}}"#.utf8).write(to: file)
        try MootProductIdentity.Settings.writeNestedValues([
            (path: ["recall_compression", "profiles", "fast", "ort_library"], value: "/new/libonnxruntime.dylib"),
            (path: ["recall_compression", "profiles", "a.b", "ort_library"], value: "/x"),
        ], configurationDirectory: dir)
        let expected = Data(#"{"recall_compression":{"profiles":{"fast":{"ort_library":"/new/libonnxruntime.dylib","threads":"2"},"a.b":{"ort_library":"/x"}},"other":"x"},"daemon":{"stats_store":"/s"}}"#.utf8)
        #expect(try json(Data(contentsOf: file)) == json(expected))
    }

    @Test func write_nested_values_missing_directory() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let configDir = dir.appendingPathComponent("missing/config", isDirectory: true)
        try MootProductIdentity.Settings.writeNestedValues([
            (path: ["recall_compression", "profiles", "fast", "ort_library"], value: "/x"),
        ], configurationDirectory: configDir)
        let expected = Data(#"{"recall_compression":{"profiles":{"fast":{"ort_library":"/x"}}}}"#.utf8)
        #expect(try json(Data(contentsOf: configDir.appendingPathComponent("config.json"))) == json(expected))
    }

    #if os(macOS) || os(Linux)
    @Test(arguments: [
        (#"{"recall_compression":{"profiles":"text"}}"#, "config.json recall_compression.profiles is not a JSON object"),
        (#"{"recall_compression":{"profiles":{"fast":null}}}"#, "config.json recall_compression.profiles.fast is not a JSON object"),
        (#"{"recall_compression":42}"#, "config.json recall_compression is not a JSON object"),
    ])
    func write_nested_values_refusal_unchanged(contents: String, reason: String) throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let fm = FileManager.default
        let target = dir.appendingPathComponent("target.json")
        let link = dir.appendingPathComponent("config.json")
        let middle = dir.appendingPathComponent("middle")
        let bytes = Data(contents.utf8)
        try bytes.write(to: target)
        try fm.createSymbolicLink(atPath: middle.path, withDestinationPath: "target.json")
        try fm.createSymbolicLink(atPath: link.path, withDestinationPath: "middle")
        var actual: String?
        do {
            try MootProductIdentity.Settings.writeNestedValues([
                (path: ["daemon", "stats_store"], value: "/changed"),
                (path: ["recall_compression", "profiles", "fast", "ort_library"], value: "/x"),
            ], configurationDirectory: dir)
        } catch let error as MootProductIdentity.Settings.WriteError {
            actual = error.reason
        }
        #expect(actual == reason)
        #expect(try Data(contentsOf: target) == bytes)
        #expect(try fm.destinationOfSymbolicLink(atPath: link.path) == "middle")
        #expect(try fm.destinationOfSymbolicLink(atPath: middle.path) == "target.json")
        #expect(try fm.contentsOfDirectory(atPath: dir.path).sorted() == ["config.json", "middle", "target.json"])
    }

    @Test func write_nested_values_link_mode() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        let fm = FileManager.default
        let target = dir.appendingPathComponent("target.json")
        let link = dir.appendingPathComponent("config.json")
        let middle = dir.appendingPathComponent("middle")
        try Data(#"{"other":"kept"}"#.utf8).write(to: target)
        try fm.setAttributes([.posixPermissions: 0o600], ofItemAtPath: target.path)
        try fm.createSymbolicLink(atPath: middle.path, withDestinationPath: "target.json")
        try fm.createSymbolicLink(atPath: link.path, withDestinationPath: "middle")
        try MootProductIdentity.Settings.writeNestedValues([
            (path: ["recall_compression", "profiles", "fast", "ort_library"], value: "/x"),
        ], configurationDirectory: dir)
        let expected = Data(#"{"other":"kept","recall_compression":{"profiles":{"fast":{"ort_library":"/x"}}}}"#.utf8)
        #expect(try json(Data(contentsOf: target)) == json(expected))
        #expect(try fm.destinationOfSymbolicLink(atPath: link.path) == "middle")
        #expect(try fm.destinationOfSymbolicLink(atPath: middle.path) == "target.json")
        #expect(try (fm.attributesOfItem(atPath: target.path)[.posixPermissions] as? NSNumber)?.intValue == 0o600)
        #expect(try fm.contentsOfDirectory(atPath: dir.path).sorted() == ["config.json", "middle", "target.json"])
    }
    #endif
}
