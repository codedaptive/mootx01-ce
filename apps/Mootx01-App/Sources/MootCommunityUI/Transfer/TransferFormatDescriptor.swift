import Foundation

/// CONTRACT-06: Daemon-reported description of a transfer format.
///
/// Requirement 3: plans must surface format recognition status.
/// The `recognized` flag is the daemon's verdict — the model never evaluates
/// format compatibility independently. An unrecognized format must block
/// execution (executionPermitted == false in the plan).
public struct TransferFormatDescriptor: Sendable, Equatable {
    /// Human-readable name of the detected format (e.g. "MOOTx01 Archive v2").
    public let name: String
    /// Whether the daemon recognized this format and can process it.
    /// false → the plan must carry executionPermitted == false.
    public let recognized: Bool

    public init(name: String, recognized: Bool) {
        self.name = name
        self.recognized = recognized
    }
}
