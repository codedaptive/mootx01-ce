// CoreAIEntrypointActor+Input.swift
//
// One input of the Core AI encoder model built from its values: checked
// against the entrypoint's descriptor and written through the array's
// storage, stride-aware, row-major, at any rank.

import CorpusKit

import CoreAI

extension CoreAIEntrypointActor where Model == AIModel, Function == InferenceFunction {

    /// The input `name` of `function` for a run on `shape`, in the type its
    /// descriptor declares, filled with `values`. A `[rows, length]` case is
    /// expected at `shape`; a `.float16Tensor` at the shape it carries.
    ///
    /// - Throws: `EncoderError.inferenceFailed` when the input is not an
    ///   array, or its declared shape is not the expected one, or its scalar
    ///   type is not the case's (int16, or float16 for both fp16 cases), or
    ///   the values do not fill the expected shape exactly.
    static func makeInput(_ function: InferenceFunction, named name: String, shape: InferenceShape,
                          values: InputValues, modelID: String) throws -> NDArray {
        guard case .ndArray(let descriptor) = function.descriptor.inputDescriptor(of: name) else {
            throw EncoderError.inferenceFailed("\(modelID): input '\(name)' is not an array")
        }
        let expected: [Int]
        let scalarType: NDArray.ScalarType
        let count: Int
        switch values {
        case .int16(let scalars):
            (expected, scalarType, count) = ([shape.rows, shape.length], .int16, scalars.count)
        case .float16(let scalars):
            (expected, scalarType, count) = ([shape.rows, shape.length], .float16, scalars.count)
        case .float16Tensor(let scalars, let carried):
            (expected, scalarType, count) = (carried, .float16, scalars.count)
        }
        guard descriptor.shape == expected else {
            throw EncoderError.inferenceFailed(
                "\(modelID): input '\(name)' is \(descriptor.shape), the entrypoint for \(expected) was expected")
        }
        guard descriptor.scalarType == scalarType else {
            throw EncoderError.inferenceFailed(
                "\(modelID): input '\(name)' is \(descriptor.scalarType), expected \(scalarType)")
        }
        guard count == expected.reduce(1, *) else {
            throw EncoderError.inferenceFailed(
                "\(modelID): input '\(name)' got \(count) values for its shape \(expected)")
        }
        var array = NDArray(descriptor: descriptor)
        switch values {
        case .int16(let scalars):
            fill(&array, with: scalars)
        case .float16(let scalars), .float16Tensor(let scalars, _):
            fill(&array, with: scalars)
        }
        return array
    }

    /// Write row-major `values` into `array` through its strides; `values`
    /// holds exactly the array's element count (`makeInput` checks it).
    private static func fill<Scalar: BitwiseCopyable>(_ array: inout NDArray, with values: [Scalar]) {
        let view = array.mutableView(as: Scalar.self)
        view.withUnsafeMutablePointer { ptr, shape, strides in
            forEachRun(shape: shape, strides: strides) { offset, stride, count, first in
                for c in 0..<count {
                    ptr[offset + c * stride] = values[first + c]
                }
            }
        }
    }

    /// Visit an array's elements row-major in runs along its last axis, so
    /// the per-element work is one inner loop (a 64×384×1×128 array is
    /// 24,576 runs of 128, not 3 million index computations). `body` gets
    /// the storage offset of the run's first element, the last axis's
    /// stride, the run's length, and the row-major index of its first
    /// element. A rank-0 array is one run of one element at offset 0.
    static func forEachRun(
        shape: Span<Int>, strides: Span<Int>,
        _ body: (_ offset: Int, _ stride: Int, _ count: Int, _ first: Int) -> Void
    ) {
        let rank = shape.count
        guard rank > 0 else {
            body(0, 0, 1, 0)
            return
        }
        let count = shape[rank - 1]
        let runs = (0..<rank - 1).reduce(1) { $0 * shape[$1] }
        var index = [Int](repeating: 0, count: rank - 1)
        var offset = 0
        for run in 0..<runs {
            body(offset, strides[rank - 1], count, run * count)
            // Advance the outer index like an odometer, keeping `offset` in
            // step: a carry out of an axis rewinds its stride steps.
            var axis = rank - 2
            while axis >= 0 {
                index[axis] += 1
                offset += strides[axis]
                if index[axis] < shape[axis] { break }
                offset -= index[axis] * strides[axis]
                index[axis] = 0
                axis -= 1
            }
        }
    }
}
