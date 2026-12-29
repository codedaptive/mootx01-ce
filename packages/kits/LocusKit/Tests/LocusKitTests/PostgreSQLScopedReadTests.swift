// PostgreSQLScopedReadTests.swift
//
// A Swift LocusKit estate on PostgreSQL, live: it opens, files drawers in two
// wings, resolves a drawer's node to its wing and room, and answers the wing-
// and room-scoped reads.
//
// Every LocusKit id column is TEXT. PostgreSQL has no `text = uuid` operator,
// so an id bound as a native uuid parameter fails the first node lookup; ids
// bind as the uppercase text the column stores (LOCUSKIT_SPEC § ID binding).
//
// Id lookups match the lowercase TEXT that Rust writes as well as the uppercase
// TEXT Swift writes, both bound as text parameters (`RustSpelledTree`,
// RustSpelledTree.swift).
//
// Two kinds of case share this suite and one database.
//
// - The two optional cases (liveWingAndRoomScopedReadsReturnTheirRows and
//   liveRustSpelledNodeTreeIsFoundBySwiftLookups) are gated on
//   POSTGRES_TEST_URL: without it each returns early and still passes, so only
//   the live log proves it ran.
// - The live upgrade case (liveUpgradeMarksSourceLessWholeFloorsOnce) runs with
//   a non-empty POSTGRES_TEST_URL. Without one it fails only when
//   POSTGRES_TEST_REQUIRED is exactly "1"; otherwise it cancels with a skip record.
//
// Every case opens the one database that URL names (tables in PersistenceKit's
// fixed schema `moot`, one database per estate), so cases and earlier runs share
// one estate, and none assumes that estate starts empty. The optional cases use
// fresh wing, room and node names and count only their own rows. The live
// upgrade case uses fresh fact IDs, deletes only its own fact rows on success
// and on failure, and compares every nonfixture fact before and after each
// backfill. Already-correct shared rows may remain; unexpected upgrade work
// must fail.
//
// The optional cases are in PostgreSQLScopedReadTests+ScopedReads.swift and the
// live upgrade case in PostgreSQLScopedReadTests+LiveUpgrade.swift.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitPostgreSQL
import SubstrateTypes
@testable import LocusKit

@Suite("LocusKit scoped reads on PostgreSQL (live)", .serialized, .scratchDirectory)
struct PostgreSQLScopedReadTests {
}
