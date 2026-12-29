// RuntimeModelAccountingContext.swift
//
// Adapts existing encoder/scorer lifetimes to the process runtime's external
// allocation ledger. The provider layer accepts callbacks rather than a
// ModelRuntimeKit dependency so the shared manager remains process-owned.

import Foundation
import CorpusKit

/// Callbacks supplied by the process owner to account an already-supported
/// encoder or pair scorer in the shared ModelRuntimeKit manager.
public struct RuntimeModelAccountingContext: Sendable {
    public typealias Register = @Sendable (ExternalModelResourceEstimate) async throws -> Void
    public typealias Release = @Sendable (String) async -> Void

    public let ownerID: String
    private let register: Register
    private let release: Release

    public init(ownerID: String, register: @escaping Register, release: @escaping Release) {
        self.ownerID = ownerID
        self.register = register
        self.release = release
    }

    func reserve(modelID: String, modelDirectory: URL) async throws -> RuntimeModelAllocationLease {
        guard !ownerID.isEmpty else {
            throw EncoderError.loadFailed("runtime accounting owner ID is empty")
        }
        let installed = try Self.installedBytes(in: modelDirectory)
        // Same bound as the native Tiny admission path: 3x installed bytes
        // plus 512 MiB for runtime state and conversion workspace. This is a
        // conservative estimate, never reported as measured process memory.
        let peak = installed > (Int64.max - 536_870_912) / 3
            ? Int64.max : installed * 3 + 536_870_912
        let estimate = ExternalModelResourceEstimate(
            id: "corpus-model-\(modelID)-\(UUID().uuidString)",
            ownerID: ownerID,
            estimatedPeakBytes: peak)
        do {
            try await register(estimate)
        } catch {
            throw EncoderError.loadFailed("runtime resource admission failed for \(modelID): \(error)")
        }
        return RuntimeModelAllocationLease(id: estimate.id, release: release)
    }

    private static func installedBytes(in root: URL) throws -> Int64 {
        guard root.isFileURL, root.hasDirectoryPath,
              let enumerator = FileManager.default.enumerator(
                at: root,
                includingPropertiesForKeys: [.isRegularFileKey, .isSymbolicLinkKey, .fileSizeKey]) else {
            throw EncoderError.modelUnavailable("\(root.path): cannot enumerate model files for runtime accounting")
        }
        var total: Int64 = 0
        for case let url as URL in enumerator {
            let values: URLResourceValues
            do {
                values = try url.resourceValues(forKeys: [.isRegularFileKey, .isSymbolicLinkKey, .fileSizeKey])
            } catch {
                throw EncoderError.loadFailed("\(url.path): cannot size model asset for runtime accounting: \(error)")
            }
            guard values.isSymbolicLink != true else {
                throw EncoderError.modelUnavailable("\(url.path): symbolic model asset refused")
            }
            guard values.isRegularFile == true else { continue }
            let bytes = Int64(values.fileSize ?? 0)
            let (next, overflow) = total.addingReportingOverflow(bytes)
            guard !overflow else { throw EncoderError.loadFailed("model asset sizes overflow runtime accounting") }
            total = next
        }
        guard total > 0 else {
            throw EncoderError.modelUnavailable("\(root.path): no model bytes found for runtime accounting")
        }
        return total
    }
}
