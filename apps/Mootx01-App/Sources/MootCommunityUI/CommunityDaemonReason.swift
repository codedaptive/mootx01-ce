import Foundation

// MARK: - CommunityDaemonReason

/// One daemon-supplied reason code with its human presentation.
public struct CommunityDaemonReason: Sendable, Equatable {

    /// The verbatim machine code from the daemon or wire adapter.
    public let code: String

    /// Wrap a daemon reason code for presentation.
    public init(code: String) {
        self.code = code
    }

    /// Whether the code maps to a contract-derived human explanation.
    public var isRecognized: Bool {
        Self.mappedExplanation(forCode: code) != nil
    }

    /// The human sentence shown wherever the daemon's reason is surfaced.
    /// Unrecognized codes get an honest "not recognized" sentence; the exact
    /// code is then carried by `technicalDetail`, never invented prose.
    public var explanation: String {
        Self.mappedExplanation(forCode: code)
            ?? String(localized: "The resident daemon reported a reason this app does not recognize.")
    }

    /// Labeled technical detail naming the exact machine code. Rendered as a
    /// secondary caption under the explanation so the precise daemon word
    /// stays available without being the primary display language.
    public var technicalDetail: String {
        String(localized: "Reason code: \(code)")
    }
}
