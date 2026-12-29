// JacobiSVDCancelled.swift
//
// Part of the deterministic one-sided Jacobi SVD; the overview is in JacobiSVD.swift.

import Foundation
import SubstrateKernel

/// Cooperative cancellation before a decomposition can publish a result.
public struct JacobiSVDCancelled: Error, Sendable {
    public init() {}
}
