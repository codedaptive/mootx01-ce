import Foundation

/// A wing name paired with its hint text.
///
/// The hint is seeded as a drawer in the wing's `AI_Charter_Hint` room at
/// estate provision time.
public struct WingDefinition: Sendable, Equatable {
    /// The wing's display name (also the value stored in the `wing` column).
    public let name: String
    /// Plain-language role description seeded as the hint memory.
    public let hint: String

    public init(name: String, hint: String) {
        self.name = name
        self.hint = hint
    }
}
