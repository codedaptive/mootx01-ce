import Foundation

/// One bench run of one model (MODELRUNTIMEKIT_SPEC § The model worker
/// program, bench). The workload fields are the kit's; the process fields
/// (`peakResidentBytes`, `stackSample`, `stressProcess`) are the executable's.
public struct ModelBenchReport: Codable, Sendable, Equatable {
    /// The model's id, package id or name.
    public var model: String
    /// `encoder`, `pair`, `classifier` or `nuextract`.
    public var kind: String
    /// Distinct inputs.
    public var inputs: Int
    /// Passes over the inputs after the first call.
    public var repeats: Int
    /// Seconds of the first call, which loads the model (and, for an encoder,
    /// a scorer or the extractor, runs its first input); nil when it failed.
    public var loadSeconds: Double?
    /// Items timed after the first call: `inputs × repeats`, or more when the
    /// run must last `minimumSeconds` (failures included).
    public var items: Int
    /// Milliseconds per item, the median (nearest rank) of the items that
    /// succeeded; nil when none did.
    public var msPerItemMedian: Double?
    /// Milliseconds per item, the 95th percentile (nearest rank).
    public var msPerItemP95: Double?
    /// Items (and a failed first call) that threw.
    public var failures: Int
    /// The first error thrown.
    public var firstFailure: String?
    /// The host's load states after the run: the unit, a fallback, a refusal.
    public var loadState: [ModelLoadStatus]
    /// The process's peak resident memory, in bytes.
    public var peakResidentBytes: Int64?
    /// The stack sample taken while the items ran.
    public var stackSample: ModelBenchStackSample?
    /// The second process holding the Neural Engine during the run (`--stress`).
    public var stressProcess: Int32?
}
