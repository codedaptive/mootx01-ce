// CoreAIEntrypointActor+Floats.swift
//
// The fp16 output of the Core AI encoder model read back as `Float`s.

import CorpusKit

import CoreAI

extension CoreAIEntrypointActor where Model == AIModel, Function == InferenceFunction {

    /// An fp16 output of any rank of 1 or more as row-major `Float`s, read
    /// through its strides, and its shape.
    ///
    /// - Throws: `EncoderError.inferenceFailed` when the output is not
    ///   float16 or is rank 0.
    static func floats(from array: NDArray, named name: String, modelID: String) throws -> (values: [Float], shape: [Int]) {
        guard array.scalarType == .float16 else {
            throw EncoderError.inferenceFailed("\(modelID): '\(name)' is \(array.scalarType), expected float16")
        }
        let shape = array.shape
        guard !shape.isEmpty else {
            throw EncoderError.inferenceFailed("\(modelID): '\(name)' has rank 0, expected rank 1 or more")
        }
        let values: [Float] = array.view(as: Float16.self).withUnsafePointer { ptr, viewShape, strides in
            var out = [Float](repeating: 0, count: shape.reduce(1, *))
            forEachRun(shape: viewShape, strides: strides) { offset, stride, count, first in
                for c in 0..<count {
                    out[first + c] = Float(ptr[offset + c * stride])
                }
            }
            return out
        }
        return (values, shape)
    }
}
