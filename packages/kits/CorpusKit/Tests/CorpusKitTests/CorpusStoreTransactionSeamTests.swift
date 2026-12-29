// CorpusStoreTransactionSeamTests.swift
//
// Tests for the caller-row seams of the provider configuration, coverage and
// index-state stores: each helper reads and writes through the caller's handle,
// never the root store, and issues no transaction, open, probe or migration.
// The tests live in the CorpusStoreTransactionSeamTests+*.swift files.

import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SubstrateTypes
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

@Suite("CorpusStoreTransactionSeamTests", .scratchDirectory)
struct CorpusStoreTransactionSeamTests {

    /// Configuration reads, writes and invalidation run through the caller's handle. The
    /// uncommitted token is visible in the transaction, the stored instant is the caller's,
    /// a re-mark rewrites the one singleton row, and a malformed token reads as nil.
}
