// A helper of one vector, used by ScalarQuotingTests, VaultCSVScalarTests, DatasetCSVScalarTests and the integration VaultDatasetScalarRoundTripTests.

/// UTF-8 bytes, so comparison is byte-for-byte and not canonical equivalence.
package func bytes(_ text: String) -> [UInt8] { Array(text.utf8) }
