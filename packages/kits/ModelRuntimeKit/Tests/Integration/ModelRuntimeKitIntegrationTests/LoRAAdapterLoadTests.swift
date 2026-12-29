// codechi:test zit
import Foundation
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

@Suite("LoRA adapter load")
struct LoRAAdapterLoadTests {
    @Test("tensors come in base feed order with only B scaled; reversed manifests are refused", arguments: [false, true])
    func loadsInFeedOrder(reversed: Bool) throws {
        let directory = try LoRAFixtureWriter.temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        var spec = LoRAFixtureWriter.Spec()
        spec.projections = ["v_proj", "q_proj"]
        try LoRAFixtureWriter.writeAdapter(id: "contact", spec, elements: [
            "layers.0.v_proj.a": [15360, 16384, 16896], "layers.0.v_proj.b": [15360, 16896],
            "layers.0.q_proj.a": [16896, 15360, 16384], "layers.0.q_proj.b": [16384, 17408],
        ], reversed: reversed, to: directory)

        let base = try LoRABaseManifest(data: LoRAFixtureWriter.baseManifest(spec))
        if reversed {
            #expect(throws: LoRARefusal.malformedManifest(adapter: "contact", reason: "tensors are not in feed order")) {
                try LoRAAdapter.load(directory: directory, base: base)
            }
            return
        }
        let adapter = try LoRAAdapter.load(directory: directory, base: base)
        #expect(adapter.adapterID == "contact" && adapter.templates == ["contact"])
        #expect(adapter.rank == 1 && adapter.alpha == 2)
        #expect(adapter.tensors == [
            LoRATensor(name: "layers.0.v_proj.a", shape: [1, 3], bits: [15360, 16384, 16896]),
            LoRATensor(name: "layers.0.v_proj.b", shape: [2, 1], bits: [16384, 17920]),
            LoRATensor(name: "layers.0.q_proj.a", shape: [1, 3], bits: [16896, 15360, 16384]),
            LoRATensor(name: "layers.0.q_proj.b", shape: [2, 1], bits: [17408, 18432]),
        ])
        let onDisk = try ["adapter-manifest.json", "adapter.safetensors"].reduce(Int64(0)) {
            try $0 + Int64(Data(contentsOf: directory.appendingPathComponent($1)).count)
        }

        try Data([1, 2, 3]).write(to: directory.appendingPathComponent("extra"))
        try LoRAFixtureWriter.writeInstallRecord(
            files: ["adapter-manifest.json", "adapter.safetensors", "extra"], to: directory)
        #expect(try LoRAAdapter.load(directory: directory, base: base).installedBytes == onDisk + 3)
    }

    @Test
    func anAdapterWithNoInstallRecordIsNotInstalled() throws {
        let root = try LoRAFixtureWriter.temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: root) }
        let directory = root.appendingPathComponent("contact")
        try LoRAFixtureWriter.writeAdapter(id: "contact", to: directory)
        try? FileManager.default.removeItem(at: directory.appendingPathComponent("model-package.json"))
        let base = try LoRABaseManifest(data: LoRAFixtureWriter.baseManifest())
        #expect(throws: LoRARefusal.adapterNotInstalled(adapter: "contact")) {
            try LoRAAdapter.load(directory: directory, base: base)
        }
    }

    @Test(arguments: [
        (false, LoRARefusal.tensorNamesMismatch(adapter: "contact", missing: ["layers.0.q_proj.a", "layers.0.q_proj.b"], unexpected: [])),
        (true, LoRARefusal.shapeMismatch(adapter: "contact", tensor: "layers.0.q_proj.a", expected: [1, 3], found: [1, 4])),
    ])
    func refuses(wider: Bool, refusal: LoRARefusal) throws {
        var spec = LoRAFixtureWriter.Spec()
        spec.inputDimension = 4
        let file = try wider ? LoRAFixtureWriter.tensorFile(spec) : LoRAFixtureWriter.safetensors(header: Data("{}".utf8), body: [])
        let root = try LoRAFixtureWriter.temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: root) }
        let directory = root.appendingPathComponent("package")
        try LoRAFixtureWriter.writeAdapter(id: "contact", tensorFile: file, to: directory)
        let base = try LoRABaseManifest(data: LoRAFixtureWriter.baseManifest())
        #expect(throws: refusal) { try LoRAAdapter.load(directory: directory, base: base) }
    }

    @Test(arguments: [
        ("adapter.safetensors", "adapter-manifest.json is not listed in the install record"),
        ("adapter-manifest.json", "adapter.safetensors is not listed in the install record"),
    ])
    func refusesIncompleteRecord(listed: String, reason: String) throws {
        let directory = try LoRAFixtureWriter.temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        try Data([1]).write(to: directory.appendingPathComponent(listed))
        try LoRAFixtureWriter.writeInstallRecord(files: [listed], to: directory)
        let base = try LoRABaseManifest(data: LoRAFixtureWriter.baseManifest())
        #expect(throws: LoRARefusal.malformedManifest(adapter: directory.lastPathComponent, reason: reason)) {
            try LoRAAdapter.load(directory: directory, base: base)
        }
    }

    @Test(arguments: [nil, "runtime-lora-v1.json", "adapter.json"] as [String?])
    func refusesAMissingFile(alternate: String?) throws {
        let root = try LoRAFixtureWriter.temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: root) }
        let directory = root.appendingPathComponent("package")
        let base = try LoRABaseManifest(data: LoRAFixtureWriter.baseManifest())
        try LoRAFixtureWriter.writeAdapter(id: "contact", to: directory)
        let reason: String
        if let alternate {
            try FileManager.default.moveItem(at: directory.appendingPathComponent("adapter-manifest.json"),
                                             to: directory.appendingPathComponent(alternate))
            try LoRAFixtureWriter.writeInstallRecord(files: [alternate, "adapter.safetensors"], to: directory)
            reason = "adapter-manifest.json is not listed in the install record"
        } else {
            try FileManager.default.removeItem(at: directory.appendingPathComponent("adapter.safetensors"))
            reason = "install record: model package is missing adapter.safetensors"
        }
        #expect(throws: LoRARefusal.malformedManifest(adapter: "package", reason: reason)) {
            try LoRAAdapter.load(directory: directory, base: base)
        }
    }

    @Test("a changed adapter manifest fails verification before parsing")
    func verifyAdapter() throws {
        let root = try LoRAFixtureWriter.temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: root) }
        let directory = root.appendingPathComponent("package")
        try LoRAFixtureWriter.writeAdapter(id: "contact", to: directory)
        let manifest = directory.appendingPathComponent("adapter-manifest.json")
        try Data("{}".utf8).write(to: manifest)
        try LoRAFixtureWriter.writeInstallRecord(files: ["adapter-manifest.json", "adapter.safetensors"], to: directory)
        try Data("[]".utf8).write(to: manifest)
        let base = try LoRABaseManifest(data: LoRAFixtureWriter.baseManifest())
        #expect(throws: LoRARefusal.malformedManifest(adapter: "package",
            reason: "install record: adapter-manifest.json does not match its pinned sha256")) {
            try LoRAAdapter.load(directory: directory, base: base)
        }
    }
    @Test("base package verification precedes manifest checks", arguments: [
        ("development", nil), ("verified", nil),
        ("unlisted", "base-manifest.json is not listed in the install record"),
        ("changed", "install record: model.bin does not match its pinned sha256"),
    ] as [(String, String?)])
    func readBase(scenario: String, reason: String?) throws {
        let directory = try LoRAFixtureWriter.temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        var files = ["model.bin"]
        let asset = directory.appendingPathComponent("model.bin")
        try Data([1]).write(to: asset)
        if scenario != "unlisted" {
            try LoRAFixtureWriter.writeBase(to: directory)
            files.append("base-manifest.json")
        }
        if scenario != "development" { try LoRAFixtureWriter.writeInstallRecord(files: files, to: directory) }
        if scenario == "changed" { try Data([2]).write(to: asset) }
        if let reason {
            #expect(throws: LoRARefusal.malformedBaseManifest(reason: reason)) {
                try LoRABaseManifest.read(directory: directory)
            }
        } else {
            #expect(try LoRABaseManifest.read(directory: directory).adapterInputs.count == 2)
        }
    }

    @Test("a package without a base manifest is refused")
    func missingBase() throws {
        let directory = try LoRAFixtureWriter.temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        #expect { try LoRABaseManifest.read(directory: directory) } throws: { error in
            if case .malformedBaseManifest = error as? LoRARefusal { true } else { false }
        }
    }
}
