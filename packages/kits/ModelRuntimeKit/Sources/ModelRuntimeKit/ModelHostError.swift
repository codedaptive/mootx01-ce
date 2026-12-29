import Foundation

/// What a `ModelHost` fails a request with before any model runs.
public enum ModelHostError: Error, Equatable, Sendable, CustomStringConvertible {
    /// No loader for the model in this process.
    case notHosted(String)
    /// The model is waiting or off (`ModelHost.loadStates`).
    case unavailable(model: String, state: ModelLoadState, reason: String?)
    /// A backend load in flight when `ModelHost.unloadAll(within:)`, or
    /// `ModelHost.unloadBackend` for its package, ran: discarded, its package id given. Nothing was stored or recorded for it.
    case unloaded(String)
    /// A `ModelHost.hostedModel` request for another type than the one the value
    /// hosted, or in flight, under the model name given was first requested as.
    /// Nothing was made or recorded for it.
    case hostedAsAnotherType(String)

    public var description: String {
        switch self {
        case .notHosted(let model): "\(model): not hosted by this process"
        case .unavailable(let model, let state, let reason): "\(model): \(state.rawValue)" + (reason.map { ": \($0)" } ?? "")
        case .unloaded(let packageID): "\(packageID): unloaded while it loaded"
        case .hostedAsAnotherType(let model): "\(model): hosted as another type"
        }
    }
}
