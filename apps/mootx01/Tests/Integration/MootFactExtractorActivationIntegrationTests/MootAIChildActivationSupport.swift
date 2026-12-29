#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
@testable import FactExtractionKitProviders
import CorpusKitProviders
import Darwin
import Foundation
import ModelRuntimeKit
import MootProductIdentity
import Testing
@testable import MootFactExtractorActivation
@testable import Mootx01TestSupport

/// A class defined in this test bundle: `Bundle(for:)` on it names the bundle
/// that sits beside the built `mootx01`.
final class MootAIChildBundleMarker {}

/// The built `mootx01` the test build placed beside this test bundle.
func productBinary() throws -> URL {
    let binary = Bundle(for: MootAIChildBundleMarker.self).bundleURL.deletingLastPathComponent()
        .appendingPathComponent("mootx01")
    try #require(FileManager.default.isExecutableFile(atPath: binary.path), "the built mootx01 is missing at \(binary.path)")
    return binary
}

/// The built `mootai` where an install places it beside `mootx01`
/// (`InstalledShare.mootaiExecutable`): the child the product's models run in.
func productMootAI() throws -> URL {
    let mootai = MootProductIdentity.InstalledShare.mootaiExecutable(executableURL: try productBinary())
    try #require(FileManager.default.isExecutableFile(atPath: mootai.path), "the built mootai is missing at \(mootai.path)")
    return mootai
}

/// A fresh slot holding a child of the built `mootai`, installed by the
/// product's own install (`ProcessModelRuntime.installMootAIChild`) under
/// default settings.
func builtMootAISlot() throws
    -> (slot: ProcessModelRuntime.MootAIChildSlot, child: MootAIChild) {
    let slot = ProcessModelRuntime.MootAIChildSlot()
    let settings = FileManager.default.temporaryDirectory.appendingPathComponent("mootai-settings-\(UUID().uuidString)")
    let child = try #require(ProcessModelRuntime.installMootAIChild(settingsDirectory: settings,
                                                                     executableURL: try productBinary(), into: slot))
    return (slot, child)
}

/// The live children of this process running `executable` as `subcommand`:
/// the `mootai serve` child hosts the Tiny, the finder members and the judge.
func childProcesses(running executable: URL, subcommand: String) -> [pid_t] {
    var pids = [pid_t](repeating: 0, count: 64)
    let count = pids.withUnsafeMutableBufferPointer {
        proc_listchildpids(getpid(), $0.baseAddress, Int32($0.count * MemoryLayout<pid_t>.size))
    }
    guard count > 0 else { return [] }
    let target = executable.resolvingSymlinksInPath().path
    return pids.prefix(Int(count)).filter { pid in
        var buffer = [CChar](repeating: 0, count: Int(MAXPATHLEN) * 4)
        guard proc_pidpath(pid, &buffer, UInt32(buffer.count)) > 0 else { return false }
        let path = String(decoding: buffer.prefix { $0 != 0 }.map { UInt8(bitPattern: $0) }, as: UTF8.self)
        return URL(fileURLWithPath: path).resolvingSymlinksInPath().path == target
            && processArguments(pid).dropFirst().first == subcommand
    }
}

/// A process's argument vector (`KERN_PROCARGS2`: a 32-bit argc, the executable
/// path, NUL padding, then argc NUL-terminated arguments), or empty when it
/// cannot be read.
func processArguments(_ pid: pid_t) -> [String] {
    var mib: [Int32] = [CTL_KERN, KERN_PROCARGS2, pid]
    var size = 0
    guard sysctl(&mib, 3, nil, &size, nil, 0) == 0, size > MemoryLayout<Int32>.size else { return [] }
    var bytes = [UInt8](repeating: 0, count: size)
    guard sysctl(&mib, 3, &bytes, &size, nil, 0) == 0 else { return [] }
    let argc = bytes.withUnsafeBytes { Int($0.load(as: Int32.self)) }
    var index = MemoryLayout<Int32>.size
    while index < size, bytes[index] != 0 { index += 1 }    // the executable path
    while index < size, bytes[index] == 0 { index += 1 }    // its padding
    var arguments: [String] = []
    while arguments.count < argc, index < size {
        let start = index
        while index < size, bytes[index] != 0 { index += 1 }
        arguments.append(String(decoding: bytes[start..<index], as: UTF8.self))
        index += 1
    }
    return arguments
}

/// Loads every package in `child`, as the product factory does for a hosted package.
struct ChildFactory: ModelRuntimeBackendFactory {
    let child: MootAIChild
    let judgeTemplate: String?
    func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        try await child.backend(descriptor: descriptor,
            judgeTemplateSHA256: descriptor.backendABI == FactJudgeRuntime.backendABI ? judgeTemplate : nil)
    }
}

func manager(_ factory: any ModelRuntimeBackendFactory) -> ModelRuntimeManager {
    ModelRuntimeManager(limitBytes: 1 << 40, hostPolicy: .worker, factory: factory)
}

/// Every seed member's descriptor, by seed name.
func memberDescriptors(_ package: FactFinderPackage) throws -> [String: ModelPackageDescriptor] {
    var descriptors: [String: ModelPackageDescriptor] = [:]
    for member in package.members {
        descriptors[member.seed.name] = member.variant.kind == .gliclass
            ? try ProcessModelRuntime.gliclassMemberDescriptor(directory: member.seed.directory)
            : try ProcessModelRuntime.arcticMemberDescriptor(directory: member.seed.directory)
    }
    return descriptors
}

/// A stub judge package over `templateSHA256` whose table scores one candidate.
func stubJudge(templateSHA256: String) throws -> URL {
    let root = FileManager.default.temporaryDirectory.appendingPathComponent("mootai-judge-\(UUID().uuidString)")
    do {
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        let table = Data(#"{"default_confidence":0.4,"entries":[{"template":"age","fields":{"age":"36"},"confidence":0.875}]}"#.utf8)
        try table.write(to: root.appendingPathComponent(StubFactJudge.tableName))
        let manifest: [String: Any] = ["schema_version": FactJudgePackage.schemaVersion, "architecture": FactJudgePackage.stubArchitecture,
            "prompt_format": "judge-prompt-v1", "template_sha256": templateSHA256,
            "files_sha256": [StubFactJudge.tableName: FinderPackageFixture.sha(table)]]
        try JSONSerialization.data(withJSONObject: manifest).write(to: root.appendingPathComponent(FactJudgePackage.manifestName))
        return root
    } catch {
        // The caller never receives the path on a throw, so this block deletes the directory.
        try? FileManager.default.removeItem(at: root)
        throw error
    }
}

#endif
