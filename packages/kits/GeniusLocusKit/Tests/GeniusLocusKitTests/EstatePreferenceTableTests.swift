// EstatePreferenceTableTests.swift
//
// The estate preferences table (EstatePreferenceTable.swift):
//
//   rows        — provision creates the table; an estate without it reads
//                 every row unset; set, read back, overwrite and remove; a row
//                 a later build wrote is skipped.
//   protection  — on a full-database (SQLCipher) estate and on a row-encryption
//                 estate the stored bytes never hold the plain value; on a
//                 plaintext estate (the unencrypted mode) they do, which is
//                 what makes the two checks discriminate; an encrypted file
//                 opened without its key refuses rather than reading or
//                 creating a plaintext table.
//   jev rows    — only setJevJudge writes the switch and the key (the generic
//                 setter refuses them); each row written appends one audit
//                 event naming the row and the action, never the value, with
//                 the estate's UUID; other rows raise none (ruling J3 B).
//   clear text  — a key on a plaintext estate (in-memory included) is refused
//                 without the opt-in and stored with it; an encrypted estate
//                 needs none (ruling J4 B).
//
//   levels      — a quality level row per fact kind: set, read back and
//                 overwrite; an unknown kind or level is refused with nothing
//                 written; the known kinds are the router config's templates.
//   timestamps  — updated_at is the codec's whole-second text (ISO8601.swift)
//                 at the edge instants: the 1582 calendar change, year 0001,
//                 year 9999, and an instant past 9999 clamped to its last
//                 second (K-279). A generic write and a Jev write both; the
//                 Jev audit HLC carries the same clamped millisecond. A NaN,
//                 infinite or fractional Date maps the same way (Swift only).
//
// The cases live in the extension files beside this one: rows in +Rows,
// protection and clear text in +Protection, jev rows in +JevRows, levels in
// +QualityLevels, timestamps in +Timestamps.
//
// The value used for the secret is a canned fixture string, never a real key.
// Rust twin: rust/tests/estate_preference_table_tests.rs.

import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite("Estate preferences table")
struct EstatePreferenceTableTests {}
