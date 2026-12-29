// EngramLib+WireError.swift
//
// The name EngramLib gives the wire-form error, so a consumer that imports
// only EngramLib can catch it by name.

import SubstrateTypes

extension EngramLib {
    /// The error `Engram(wireBytes:)` throws when its input is not 32 bytes.
    /// Its one case, `invalidWireLength(Int)`, carries the length received.
    /// It names the substrate's `Fingerprint256Error`, so a consumer that
    /// imports only EngramLib can catch it by name.
    public typealias WireError = Fingerprint256Error
}
