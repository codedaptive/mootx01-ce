import Foundation

/// The key every vector's copy is written with and read back with. Thirty-two
/// bytes of 7, the same key the table-name tests use.
public let rowidTestKey = Data(repeating: 7, count: 32)
