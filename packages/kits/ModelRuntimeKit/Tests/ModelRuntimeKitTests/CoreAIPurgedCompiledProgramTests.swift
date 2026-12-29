#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import Synchronization
import Testing
@testable import ModelRuntimeKit
@testable import ModelRuntimeKitProviders

extension CoreAIModelLoadTests {
    @Test("pinned compile retries a purged program once", arguments: [
        PurgeRow(testDescription: "purge then success", script: .errors([.purge]), flags: 0,
                 outcome: .compiled,
                 options: [.init(preferredComputeUnitKind: .neuralEngine), .init(preferredComputeUnitKind: .neuralEngine), .init(preferredComputeUnitKind: .gpu)],
                 deleted: []),
        PurgeRow(testDescription: "purge twice", script: .errors([.purge, .purge]), flags: 0,
                 outcome: .failed("purged compiled program: model.aimodel; assets cleared: 1; cleared again: 0"),
                 options: [.init(preferredComputeUnitKind: .neuralEngine), .init(preferredComputeUnitKind: .neuralEngine), .init(preferredComputeUnitKind: .gpu)],
                 deleted: []),
        PurgeRow(testDescription: "purge then other error", script: .errors([.purge, .other]), flags: 4,
                 outcome: nil,
                 options: [.init(preferredComputeUnitKind: .neuralEngine), .init(preferredComputeUnitKind: .neuralEngine), .init(preferredComputeUnitKind: .gpu)],
                 deleted: []),
        PurgeRow(testDescription: "other error pinned", script: .errors([.other]), flags: 12,
                 outcome: nil, options: [.init(preferredComputeUnitKind: .neuralEngine)], deleted: []),
        PurgeRow(testDescription: "stale entry, deleter removes nothing", script: .staleEntry, flags: 0,
                 outcome: .compiled,
                 options: [.init(preferredComputeUnitKind: .neuralEngine), .init(preferredComputeUnitKind: .neuralEngine), .init(preferredComputeUnitKind: .gpu)],
                 deleted: []),
        PurgeRow(testDescription: "missing engine: purge then success", script: .errors([.purge]), flags: 2,
                 outcome: .compiled,
                 options: [.init(preferredComputeUnitKind: .neuralEngine), .init(preferredComputeUnitKind: .neuralEngine), .init(preferredComputeUnitKind: .gpu)],
                 deleted: []),
        PurgeRow(testDescription: "missing engine: purge twice", script: .errors([.purge, .purge]), flags: 2,
                 outcome: .failed("purged compiled program: model.aimodel; assets cleared: 1; cleared again: 0"),
                 options: [.init(preferredComputeUnitKind: .neuralEngine), .init(preferredComputeUnitKind: .neuralEngine), .init(preferredComputeUnitKind: .gpu)],
                 deleted: []),
        PurgeRow(testDescription: "unreadable hash fails both clears", script: .errors([.purge, .purge]), flags: 32,
                 outcome: nil,
                 options: [.init(preferredComputeUnitKind: .neuralEngine), .init(preferredComputeUnitKind: .neuralEngine)],
                 deleted: []),
        PurgeRow(testDescription: "sibling compile fails", script: .errors([.purge]), flags: 16,
                 outcome: .compiled,
                 options: [.init(preferredComputeUnitKind: .neuralEngine), .init(preferredComputeUnitKind: .neuralEngine), .init(preferredComputeUnitKind: .gpu)],
                 deleted: []),
    ])
    func purgeRecoveryPinned(_ row: PurgeRow) async throws {
        let (url, cache) = try hashedAsset(entryInPlace: true)
        let hash = try #require(FileManager.default.enumerator(at: url, includingPropertiesForKeys: nil)?.allObjects
            .compactMap { $0 as? URL }.first { $0.lastPathComponent == "main.hash" })
        defer {
            try? FileManager.default.setAttributes([.posixPermissions: 0o644], ofItemAtPath: hash.path)
            try? FileManager.default.removeItem(at: cache.deletingLastPathComponent())
        }
        if row.flags & 32 != 0 { try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: hash.path) }
        let deletions = PurgeDeletions(), options = Mutex<[SpecializationOptions]>([])
        let ownEntry = cache.appendingPathComponent("\(CoreAICompiledCache.currentOSVersion)/\(CoreAICompiledCache.cacheFolderName())/\(hashedAssetHex)")
        let compiles = await withEngineGuard(nil) {
            await CoreAIModelLoad.$compiledEntryDeleter.withValue({ asset in
                deletions.names.withLock { $0.append(asset.lastPathComponent) }
            }) {
                await CoreAIModelLoad.$unitEntryReader.withValue({ _, unit in unit != .neuralEngine || row.flags & 2 == 0 }) {
                    await ModelCompileAhead.compileUnits(model: "member", units: [.neuralEngine], announce: { _, _ in }) { _ in
                        try await CoreAIModelLoad.load(url, name: "member", preferring: .neuralEngine,
                                                       recordingIn: ModelPlacements(), rule: .fallBack, gpuFirst: [],
                                                       refusedInProcess: { false }, noteRefusal: {}, cacheRoot: cache) { option in
                            let call = options.withLock { $0.append(option); return $0.count }
                            if row.flags & 16 != 0 && option == SpecializationOptions(preferredComputeUnitKind: .gpu) {
                                throw CoreAILoadErrorKind.other.error
                            }
                            switch row.script {
                            case .errors(let errors):
                                if call <= errors.count { throw errors[call - 1].error }
                            case .staleEntry:
                                if FileManager.default.fileExists(atPath: ownEntry.path) { throw CoreAILoadErrorKind.purge.error }
                            }
                        }
                    }
                }
            }
        }
        #expect(options.withLock { $0 } == row.options)
        #expect(deletions.names.withLock { $0 } == row.deleted)
        #expect(FileManager.default.fileExists(atPath: ownEntry.path) == (row.flags & (8 | 32) != 0))
        #expect(FileManager.default.fileExists(atPath: cache.appendingPathComponent("25A1/mootai/\(hashedAssetHex)").path))
        if let outcome = row.outcome {
            #expect(compiles == [ModelUnitCompile(model: "member", unit: .neuralEngine, outcome: outcome)])
        } else {
            #expect(compiles.count == 1)
            if let result = compiles.first, case .failed(let reason) = result.outcome {
                #expect(result.model == "member" && result.unit == .neuralEngine)
                if row.flags & 32 != 0 {
                    let failure = "cannot read \(hash.path): The file “main.hash” couldn’t be opened because you don’t have permission to view it."
                    #expect(reason == "purged compiled program: model.aimodel; assets cleared: 0; cleared again: 0; clear failed: \(failure); clear failed again: \(failure)")
                }
                if row.flags & 4 != 0 {
                    #expect(reason == String(String(describing: CoreAILoadErrorKind.other.error).split(separator: "\n", maxSplits: 1).first ?? ""))
                }
            } else {
                Issue.record("expected a failed compile outcome")
            }
        }
    }

    @Test("pinned purge keeps each asset failure in order")
    func purgeRecoveryPinnedMultipleAssets() async throws {
        let (first, cache) = try hashedAsset(entryInPlace: true)
        let (second, secondCache) = try hashedAsset(entryInPlace: false)
        let hashes = try [first, second].map { asset in
            try #require(FileManager.default.enumerator(at: asset, includingPropertiesForKeys: nil)?.allObjects
                .compactMap { $0 as? URL }.first { $0.lastPathComponent == "main.hash" })
        }
        defer {
            for hash in hashes { try? FileManager.default.setAttributes([.posixPermissions: 0o644], ofItemAtPath: hash.path) }
            try? FileManager.default.removeItem(at: cache.deletingLastPathComponent())
            try? FileManager.default.removeItem(at: secondCache.deletingLastPathComponent())
        }
        for hash in hashes { try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: hash.path) }
        let results = await withEngineGuard(nil) {
            await ModelCompileAhead.compileUnits(model: "member", units: [.neuralEngine], announce: { _, _ in }) { _ in
                try await CoreAIModelLoad.load([first, second], name: "member", preferring: .neuralEngine,
                                               recordingIn: ModelPlacements(), rule: .fallBack, gpuFirst: [],
                                               refusedInProcess: { false }, noteRefusal: {}, cacheRoot: cache) { _ in
                    throw CoreAILoadErrorKind.purge.error
                }
            }
        }
        let failures = hashes.map { "cannot read \($0.path): The file “main.hash” couldn’t be opened because you don’t have permission to view it." }.joined(separator: "; ")
        let expected = "purged compiled program: model.aimodel, model.aimodel; assets cleared: 0; cleared again: 0; clear failed: \(failures); clear failed again: \(failures)"
        #expect(results == [ModelUnitCompile(model: "member", unit: .neuralEngine, outcome: .failed(expected))])
    }

    @Test("capture clear recompiles the engine and GPU")
    func purgeRecoveryCapture() async throws {
        let (url, cache) = try hashedAsset(entryInPlace: true)
        defer { try? FileManager.default.removeItem(at: cache.deletingLastPathComponent()) }
        let deletions = PurgeDeletions(), options = Mutex<[SpecializationOptions]>([])
        let compiled = Mutex<[ModelComputeUnit]>([]), queue = ModelCompileAheadQueue()
        let value = try await withEngineGuard(nil) {
            let value = try await CoreAIModelLoad.$compiledEntryDeleter.withValue({ asset in
                deletions.names.withLock { $0.append(asset.lastPathComponent) }
            }) {
                try await CoreAIModelLoad.$unitEntryReader.withValue({ _, _ in true }) {
                    try await ModelCompileAhead.loadAtUse(model: "member", queue: queue, {
                        try await CoreAIModelLoad.load(url, name: "member", preferring: .neuralEngine,
                                                       recordingIn: ModelPlacements(), rule: .fallBack, gpuFirst: [],
                                                       refusedInProcess: { false }, noteRefusal: {}, cacheRoot: cache) { option in
                            let call = options.withLock { $0.append(option); return $0.count }
                            if call == 1 { throw CoreAILoadErrorKind.purge.error }
                            return option == .cpuOnly ? "cpu" : option == SpecializationOptions(preferredComputeUnitKind: .gpu) ? "gpu" : "neuralEngine"
                        }
                    }) { model, unit in
                        compiled.withLock { $0.append(unit) }
                        return await ModelCompileAhead.compileUnits(model: model, units: [unit], announce: { _, _ in }) { _ in
                            try await CoreAIModelLoad.load(url, name: model, preferring: .neuralEngine,
                                                           recordingIn: ModelPlacements(), rule: .fallBack, gpuFirst: [],
                                                           refusedInProcess: { false }, cacheRoot: cache) { option in
                                options.withLock { $0.append(option) }
                            }
                        }
                    }
                }
            }
            await queue.whenIdle()
            return value
        }
        #expect(value == "cpu")
        #expect(compiled.withLock { $0 } == [.neuralEngine, .gpu])
        #expect(options.withLock { $0 } == [.init(preferredComputeUnitKind: .neuralEngine), .cpuOnly,
                                           .init(preferredComputeUnitKind: .neuralEngine), .init(preferredComputeUnitKind: .gpu)])
        #expect(deletions.names.withLock { $0 } == [])
        #expect(FileManager.default.fileExists(atPath: cache.appendingPathComponent("25A1/mootai/\(hashedAssetHex)").path))
    }

    @Test("purged program describes one or two clears", arguments: [
        (nil as Int?, 1, nil as String?, nil as String?, "purged compiled program: model.aimodel; assets cleared: 1"),
        (Optional(1), 1, nil, nil, "purged compiled program: model.aimodel; assets cleared: 1; cleared again: 1"),
        (Optional(0), 0, Optional("locked"), nil, "purged compiled program: model.aimodel; assets cleared: 0; cleared again: 0; clear failed: locked"),
        (Optional(0), 2, nil, nil, "purged compiled program: model.aimodel; assets cleared: 2; cleared again: 0"),
        (Optional(0), 0, Optional("locked"), Optional("busy"), "purged compiled program: model.aimodel; assets cleared: 0; cleared again: 0; clear failed: locked; clear failed again: busy"),
    ])
    func purgedProgramDescription(again: Int?, removed: Int, failure: String?, againFailure: String?, expected: String) {
        let error = CoreAIPurgedCompiledProgram(assets: "model.aimodel", removed: removed, clearFailure: failure,
                                               againRemoved: again, againClearFailure: againFailure)
        #expect(error.description == expected)
    }
}
#endif
