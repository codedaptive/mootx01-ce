import CoreFoundation
import Foundation
import Testing
import MootProductIdentity
import MootProductIdentityTestSupport

extension SettingsTests {
    @Test func writeValues_writesABooleanAsJSONTrueBesideTheStrings() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        try MootProductIdentity.Settings.writeValues(["ort_library": "/x/libonnxruntime.dylib"],
            inSection: "recall_compression", configurationDirectory: dir)
        let values: [String: MootProductIdentity.Settings.SettingValue] = [
            "enabled": .bool(true), "mode": .string("fast"),
        ]
        try MootProductIdentity.Settings.writeValues(values, inSection: "recall_compression", configurationDirectory: dir)
        let offValues: [String: MootProductIdentity.Settings.SettingValue] = ["off": .bool(false)]
        try MootProductIdentity.Settings.writeValues(offValues,
            inSection: "recall_compression", configurationDirectory: dir)
        let root = try #require(JSONSerialization.jsonObject(with: Data(contentsOf: dir.appendingPathComponent("config.json"))) as? [String: Any])
        let section = try #require(root["recall_compression"] as? [String: Any])
        let enabled = try #require(section["enabled"])
        let off = try #require(section["off"])
        #expect(CFGetTypeID(enabled as CFTypeRef) == CFBooleanGetTypeID())
        #expect(enabled as? Bool == true)
        #expect(CFGetTypeID(off as CFTypeRef) == CFBooleanGetTypeID())
        #expect(off as? Bool == false)
        #expect(section["mode"] as? String == "fast")
        #expect(section["ort_library"] as? String == "/x/libonnxruntime.dylib")
    }
}
