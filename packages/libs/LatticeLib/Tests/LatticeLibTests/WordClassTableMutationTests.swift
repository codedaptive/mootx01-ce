import Testing

/// Serializes both live-table mutation suites, including their nested tests.
/// Separate serialized suites do not exclude each other's cache swaps.
@Suite(.serialized)
struct WordClassTableMutationTests {}
