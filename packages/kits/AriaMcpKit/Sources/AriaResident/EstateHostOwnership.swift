// EstateHostOwnership.swift
import Foundation

/// Who owns the estate a host serves. An enum, not a Bool, so a call site reads
/// as a decision.
public enum EstateHostOwnership: Sendable, Equatable {
    /// The caller opened the estate and keeps it: stop never closes it, and the
    /// host writes no marker. The default estate of a serve process is this.
    case caller
    /// The host owns the estate for its lifetime: it writes the marker on start,
    /// and stop closes the estate and removes the marker. A mounted estate is this.
    case host
}
