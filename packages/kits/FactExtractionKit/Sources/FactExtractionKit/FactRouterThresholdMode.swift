import Foundation

/// How the router decides a vote passes (contract C16 v3). `bins` is the
/// default: a fixed cut byte per (variant, template). `curves` reads each
/// (variant, template) logistic confidence curve as an integer table.
public enum FactRouterThresholdMode: String, Sendable, Equatable, CaseIterable {
    case bins, curves
}
