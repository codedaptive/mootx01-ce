import Foundation
import Testing
import ModelRuntimeKit

private struct StrictNoLoad: ModelRuntimeBackendFactory {
    func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        throw RuntimeFailure.unavailableBackend
    }
}

private func strictDirectory() throws -> URL {
    let url = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
    try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
    return url
}

@Suite("Strict memory preference")
struct RuntimeMemoryPreferenceStrictTests {
    @Test("a missing preference is nil")
    func missingPreference() throws {
        let directory = try strictDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        #expect(try RuntimeMemoryPreference.read(directory: directory) == nil)
    }

    @Test("a JSON integer literal is read", arguments: [
        ("42", Int64(42)), (" 42\n", Int64(42)), ("\t42\r\n", Int64(42)),
        ("9223372036854775807", Int64.max)
    ])
    func readsJSONInteger(vector: (String, Int64)) throws {
        let directory = try strictDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        try Data(vector.0.utf8).write(to: directory.appendingPathComponent(RuntimeMemoryPreference.fileName))
        #expect(try RuntimeMemoryPreference.read(directory: directory) == vector.1)
    }

    @Test("anything but one positive JSON integer literal is refused with resourceDenied", arguments: [
        "+42", "042", "42.0", "4.2e1", "42e0", "\"42\"", "", "   ", "42 43", "0x2A",
        "\u{00A0}42", "\u{FEFF}42", "9223372036854775808", "-0", "0", "-1", "null", "[42]"
    ])
    func refusesInvalidInteger(content: String) throws {
        let directory = try strictDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        try Data(content.utf8).write(to: directory.appendingPathComponent(RuntimeMemoryPreference.fileName))
        #expect(throws: RuntimeFailure.resourceDenied) {
            try RuntimeMemoryPreference.read(directory: directory)
        }
    }

    @Test("invalid UTF-8 is resourceDenied")
    func invalidUTF8() throws {
        let directory = try strictDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        try Data([0xFF]).write(to: directory.appendingPathComponent(RuntimeMemoryPreference.fileName))
        #expect(throws: RuntimeFailure.resourceDenied) {
            try RuntimeMemoryPreference.read(directory: directory)
        }
    }

    @Test("a directory at the preference path is resourceDenied")
    func directoryAtPreferencePath() throws {
        let directory = try strictDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        try FileManager.default.createDirectory(at: directory.appendingPathComponent(RuntimeMemoryPreference.fileName), withIntermediateDirectories: false)
        #expect(throws: RuntimeFailure.resourceDenied) {
            try RuntimeMemoryPreference.read(directory: directory)
        }
    }

    @Test("an unreadable preference is resourceDenied")
    func unreadablePreference() throws {
        let directory = try strictDirectory()
        let file = directory.appendingPathComponent(RuntimeMemoryPreference.fileName)
        defer {
            try? FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: file.path)
            try? FileManager.default.removeItem(at: directory)
        }
        try Data("42".utf8).write(to: file)
        try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: file.path)
        guard (try? Data(contentsOf: file)) == nil else { return }
        #expect(throws: RuntimeFailure.resourceDenied) {
            try RuntimeMemoryPreference.read(directory: directory)
        }
    }

    @Test("nonpositive writes are refused without creating a directory", arguments: [Int64(0), -1, Int64.min])
    func refusesNonpositiveWrite(bytes: Int64) throws {
        let directory = try strictDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let target = directory.appendingPathComponent("missing", isDirectory: true)
        #expect(throws: RuntimeFailure.resourceDenied) {
            try RuntimeMemoryPreference.write(bytes: bytes, directory: target)
        }
        #expect(!FileManager.default.fileExists(atPath: target.path))
    }

    @Test("a write stores the bare decimal literal")
    func writeStoresBareDecimalLiteral() throws {
        let directory = try strictDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        try RuntimeMemoryPreference.write(bytes: 123, directory: directory)
        #expect(try Data(contentsOf: directory.appendingPathComponent(RuntimeMemoryPreference.fileName)) == Data("123".utf8))
    }

    @Test("a write the filesystem refuses is resourceDenied")
    func filesystemRefusesWrite() throws {
        let directory = try strictDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let file = directory.appendingPathComponent("regular-file")
        let original = Data("unchanged".utf8)
        try original.write(to: file)
        #expect(throws: RuntimeFailure.resourceDenied) {
            try RuntimeMemoryPreference.write(bytes: 42, directory: file)
        }
        #expect(try Data(contentsOf: file) == original)
    }

    @Test("applying a refused preference leaves the budget unchanged")
    func applyingRefusedPreference() async throws {
        let directory = try strictDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        try Data("+42".utf8).write(to: directory.appendingPathComponent(RuntimeMemoryPreference.fileName))
        let manager = ModelRuntimeManager(limitBytes: 1_000, hostPolicy: .inline, factory: StrictNoLoad())
        await #expect(throws: RuntimeFailure.resourceDenied) {
            try await RuntimeMemoryPreference.apply(directory: directory, manager: manager)
        }
        #expect(await manager.memoryBudgetBytes() == 1_000)
    }
}
