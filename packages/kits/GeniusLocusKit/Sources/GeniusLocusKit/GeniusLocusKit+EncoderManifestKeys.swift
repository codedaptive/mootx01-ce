// GeniusLocusKit+EncoderManifestKeys.swift
//
// The encoder manifest keys, their defaults and their provision/read pairs (encoder activation: GeniusLocusKit+EncoderActivation.swift).

import Foundation
import MootProductIdentity
import OSLog
import CorpusKit
import LocusKit
import CorpusKitProviders

public extension GeniusLocusKit {

    /// `embedding_provider` value that activates the span encoder.
    /// `package` so the 1.6 to 1.7 migration capsule (a sibling module) can
    /// tell the span encoder from a whole-record provider in the manifest.
    package static var encoderProviderID: String { "encoder" }

    /// Manifest key: BM25 head size the rerank stage encodes (Int).
    static var encoderHeadMetaKey: String { "encoder_head" }

    /// Manifest key: spans per inference batch in the duty (Int).
    static var encoderBatchMetaKey: String { "encoder_batch" }

    /// Default `encoder_head` when the manifest carries none.
    static var defaultEncoderHead: Int { 30 }

    /// Default `encoder_batch` when the manifest carries none: 16 on iOS
    /// (memory-constrained), 64 elsewhere.
    static var defaultEncoderBatch: Int {
#if os(iOS)
        16
#else
        64
#endif
    }

    // MARK: - Manifest keys

    /// Store `encoder_head` on the estate manifest.
    func provisionEncoderHead(_ head: Int, for handle: EstateHandle) async throws {
        let estate = try estate(for: handle)
        do {
            try await estate.setMeta(key: Self.encoderHeadMetaKey, value: String(head))
        } catch {
            throw remap(verb: "provisionEncoderHead", estateID: handle.estateUUID.uuidString, error: error)
        }
    }

    /// `encoder_head` from the manifest, or `defaultEncoderHead` when the
    /// key is absent or does not parse as a positive integer.
    func provisionedEncoderHead(for handle: EstateHandle) async -> Int {
        await positiveIntMeta(key: Self.encoderHeadMetaKey, for: handle) ?? Self.defaultEncoderHead
    }

    /// Store `encoder_batch` on the estate manifest.
    func provisionEncoderBatch(_ batch: Int, for handle: EstateHandle) async throws {
        let estate = try estate(for: handle)
        do {
            try await estate.setMeta(key: Self.encoderBatchMetaKey, value: String(batch))
        } catch {
            throw remap(verb: "provisionEncoderBatch", estateID: handle.estateUUID.uuidString, error: error)
        }
    }

    /// `encoder_batch` from the manifest, or `defaultEncoderBatch` when the
    /// key is absent or does not parse as a positive integer. When the
    /// `testEncoderBatchRead` seam is set, its answer is returned instead.
    func provisionedEncoderBatch(for handle: EstateHandle) async -> Int {
        if let read = testEncoderBatchRead { return await read(handle) }
        return await positiveIntMeta(key: Self.encoderBatchMetaKey, for: handle) ?? Self.defaultEncoderBatch
    }

    /// Fail-quiet positive-Int manifest read: a stale handle, an absent key
    /// or a malformed value all yield `nil` so a bad provision never breaks
    /// an open.
    private func positiveIntMeta(key: String, for handle: EstateHandle) async -> Int? {
        guard let estate = try? estate(for: handle),
              let raw = try? await estate.meta(key: key),
              let value = Int(raw.trimmingCharacters(in: .whitespaces)),
              value > 0 else {
            return nil
        }
        return value
    }
}
