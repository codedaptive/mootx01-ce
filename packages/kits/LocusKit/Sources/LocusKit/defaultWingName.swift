import Foundation

// "Agentic Memory" is the default wing used by `capture` when the caller
// does not pass an explicit wing. It is the AI's primary working space.
// Captures already filed under a `wing_<owner>` name are not migrated.

/// The default wing for `capture` when no explicit wing is supplied.
public let defaultWingName: String = "Agentic Memory"
