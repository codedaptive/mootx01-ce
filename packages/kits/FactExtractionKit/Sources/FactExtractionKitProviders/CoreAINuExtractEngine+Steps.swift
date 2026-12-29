import FactExtractionKit
import Foundation

#if os(macOS) && canImport(CoreAI)
import CoreAI

extension CoreAINuExtractEngine {
    func prefill(_ tokens: [Int32]) async throws -> Int32 {
        guard !tokens.isEmpty, tokens.count <= prefillTokens else {
            throw FactExtractionError.needsSubdivision("prompt exceeds the fixed prefill shape")
        }
        let shape = prefillTokens
        let inputs = tinyPrefillInputs(tokens: tokens, length: shape)
        keyCache = NDArray(shape: [1], scalarType: cacheScalarType)
        valueCache = NDArray(shape: [1], scalarType: cacheScalarType)
        var key = NDArray(shape: [layers, 1, heads, cacheLength, headDimension], scalarType: cacheScalarType)
        var value = NDArray(shape: [layers, 1, heads, cacheLength, headDimension], scalarType: cacheScalarType)
        var states = InferenceFunction.MutableViews()
        states.insert(&key, for: "cache_k")
        states.insert(&value, for: "cache_v")
        var output = try await prefillFunction.run(inputs: [
            "input_ids": NDArray(scalars: inputs.inputIDs, shape: [1, shape]),
            "attention_mask": NDArray(scalars: inputs.mask, shape: [1, shape]),
            "position": NDArray(scalars: [inputs.position], shape: [1]),
        ], states: states)
        guard let logits = output.remove("logits")?.ndArray else {
            throw FactExtractionError.inferenceFailed(
                "NuExtract prefill returned no logits")
        }
        keyCache = key
        valueCache = value
        return try tinyArgmax(logits)
    }

    func step(_ token: Int32, at position: Int) async throws -> Int32 {
        var key = NDArray(shape: [1], scalarType: cacheScalarType)
        var value = NDArray(shape: [1], scalarType: cacheScalarType)
        swap(&key, &keyCache)
        swap(&value, &valueCache)
        defer {
            swap(&key, &keyCache)
            swap(&value, &valueCache)
        }
        var states = InferenceFunction.MutableViews()
        states.insert(&key, for: "cache_k")
        states.insert(&value, for: "cache_v")
        var output = try await decodeFunction.run(inputs: [
            "input_ids": NDArray(scalars: [token], shape: [1, 1]),
            "attention_mask": NDArray(scalars: tinyStepMask(position: position, capacity: cacheLength), shape: [1, cacheLength]),
            "cache_pos": NDArray(scalars: [Int32(position)], shape: [1]),
        ], states: states)
        guard let stepLogits = output.remove("logits")?.ndArray else {
            throw FactExtractionError.inferenceFailed(
                "NuExtract decode returned no logits")
        }
        return try tinyArgmax(stepLogits)
    }

    func extend(_ tokens: [Int32], at start: Int) async throws -> Int32 {
        guard let extendFunction, let extendTokens, !tokens.isEmpty, tokens.count <= extendTokens,
              start > 0, start + extendTokens <= cacheLength else {
            throw FactExtractionError.inferenceFailed("NuExtract extend chunk does not fit the model cache")
        }
        let inputs = tinyExtendInputs(tokens: tokens, start: start, length: extendTokens, capacity: cacheLength)
        var key = NDArray(shape: [1], scalarType: cacheScalarType)
        var value = NDArray(shape: [1], scalarType: cacheScalarType)
        swap(&key, &keyCache)
        swap(&value, &valueCache)
        defer {
            swap(&key, &keyCache)
            swap(&value, &valueCache)
        }
        var states = InferenceFunction.MutableViews()
        states.insert(&key, for: "cache_k")
        states.insert(&value, for: "cache_v")
        var output = try await extendFunction.run(inputs: [
            "input_ids": NDArray(scalars: inputs.inputIDs, shape: [1, extendTokens]),
            "attention_mask": NDArray(scalars: inputs.mask, shape: [1, cacheLength]),
            "start": NDArray(scalars: [inputs.start], shape: [1]),
            "position": NDArray(scalars: [inputs.position], shape: [1]),
        ], states: states)
        guard let chunkLogits = output.remove("logits")?.ndArray else {
            throw FactExtractionError.inferenceFailed("NuExtract extend returned no logits")
        }
        return try tinyArgmax(chunkLogits)
    }
}
#endif
