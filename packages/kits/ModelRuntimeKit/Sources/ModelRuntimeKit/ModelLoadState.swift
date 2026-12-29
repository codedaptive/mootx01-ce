import Foundation

/// Where a model stands. `waiting` is never a failure: the caller keeps the
/// work and sends it again later.
public enum ModelLoadState: String, Sendable, Equatable, Codable {
    /// Running on its preferred unit.
    case running
    /// Running on a lower unit than it prefers; the reason says why.
    case runningLower
    /// The Neural Engine refused it in this process, which loads nothing on
    /// the GPU after a refusal: a fresh process started with the model
    /// GPU-first runs it.
    case waiting
    /// Missing, not hosted by this process, or broken; the reason says which.
    case off
}
