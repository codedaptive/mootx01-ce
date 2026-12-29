// Verb.swift
//
// A verb is an action on the data. There are nine, fixed by spec
// invariant I-7. New domain operations compose these verbs rather than
// extending the vocabulary.

/// One of the nine actions the substrate supports.
public enum Verb: String, CaseIterable, Sendable, Codable {
    case capture
    case reanchor
    case mutate
    case withdraw
    case expunge
    case recall
    case propose
    case associate
    case learn

    /// The flow that starts this verb: caller, substrate, or grounding.
    public var flow: Flow {
        switch self {
        case .capture, .reanchor, .mutate, .withdraw, .expunge, .recall:
            return .callerDriven
        case .propose, .associate:
            return .substrateDriven
        case .learn:
            return .groundingDriven
        }
    }
}

/// Who initiates a verb. Caller-driven verbs are invoked synchronously
/// by the application. Substrate-driven verbs are emitted by the Brain
/// layer's standing signals, not called directly. The grounding-driven
/// verb brings authoritative external reference in.
public enum Flow: String, CaseIterable, Sendable, Codable {
    case callerDriven
    case substrateDriven
    case groundingDriven
}
