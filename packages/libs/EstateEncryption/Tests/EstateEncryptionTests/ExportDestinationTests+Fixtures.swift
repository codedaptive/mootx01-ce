// ExportDestinationTests+Fixtures.swift
//
// The fixtures of the export destination guard tests. `plaintextSource` is a member of the
// suite, so the suite's calls reach it rather than the test-support helper of the same name,
// which builds a different source.

import Foundation
import EstateEncryptionTestSupport

extension ExportDestinationTests {
    /// A plaintext estate at `dir/source.sqlite`: table `t` holding the rows 1, 2, 3.
    func plaintextSource(in dir: URL) throws -> URL {
        let source = dir.appendingPathComponent("source.sqlite")
        try seedPlaintext(
            at: source, sql: "CREATE TABLE t (v INTEGER); INSERT INTO t VALUES (1), (2), (3);")
        return source
    }
}
