import Foundation

/// The frames a stack sample of the bench's process caught: proof of where a
/// model ran (a placement is the load path, not a proof). Filled by the
/// executable, which owns the process.
public struct ModelBenchStackSample: Codable, Sendable, Equatable {
    /// Lines naming Neural Engine frames (`ANERegionCallOpHandler`, `H11ANE`, ...).
    public var neuralEngineFrames: Int
    /// Lines naming GPU frames (Metal, MPSGraph, the GPU driver).
    public var gpuFrames: Int

    /// A sample's counts.
    public init(neuralEngineFrames: Int, gpuFrames: Int) {
        self.neuralEngineFrames = neuralEngineFrames
        self.gpuFrames = gpuFrames
    }
}
