// PostgreSQLStrictReadTests.swift
//
// The Swift PostgreSQL reader is strict (PERSISTENCEKIT_SPEC I-3a): SQL NULL
// reads as `.null`, and any value the declared type cannot decode throws
// `corruptStoredValue` naming the table and column, never `.null`. A `.json`
// value binds as a JSONB parameter and reads back (B-21).
//
// The unit cases decode hand-built cells and need no server. The live cases
// run on POSTGRES_TEST_URL; without it each is a recorded skip, or a failure
// when POSTGRES_TEST_REQUIRED is exactly 1 (R-259 item 4, S-168): the
// `.freshPostgreSQLDatabase` trait settles it before the body runs.
//
// The projected-read contract (`columns` non-empty, S-170) is that it decodes only
// the named columns; the projection cases in PostgreSQLStrictReadTests+Projection.swift pin it.

@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import NIOCore
import PersistenceKit
import PostgresNIO
import SubstrateTypes
import Testing

@Suite("PostgreSQL strict read and JSON bind", .serialized)
struct PostgreSQLStrictReadTests {

    // MARK: - Unit: the reader

    @Test func sqlNullReadsAsNullForEveryDeclaredType() throws {
        for type in Self.declaredTypes {
            for server in postgresServerTypes(readAs: type) {
                #expect(try decodeCell(Self.cell(nil, server), type: type, table: "t", column: "c") == .null,
                        "\(server) as \(type)")
            }
        }
    }

    /// The row reader checks the server type before nullability, so a NULL
    /// in a column whose type has drifted raises.
    @Test func sqlNullUnderAServerTypeOutsideTheAcceptedSetRaises() {
        for type in Self.declaredTypes where type != .bool {
            guard let error = Self.corruption({
                try decodeCell(Self.cell(nil, .bool), type: type, table: "t", column: "c")
            }) else { continue }
            #expect(error.text == "postgres read failed: server type \(PostgresDataType.bool) is not read as \(type)",
                    "\(type)")
        }
    }

    /// The case behind the grant rule (GENIUSLOCUSKIT_SPEC I-9a): a
    /// `revoked_at` whose server type is not a timestamp must never read as
    /// NULL, which is a live grant. It raises, and the error carries no value
    /// bytes.
    @Test func anUndecodableTimestampRaisesAndNeverReadsAsNull() {
        let text = Array("2026-13-99 not a date".utf8)
        guard let error = Self.corruption({
            try decodeCell(Self.cell(text, .text, column: "revoked_at"), type: .timestamp,
                           table: "grants", column: "revoked_at")
        }) else { return }
        #expect(error.table == "grants")
        #expect(error.column == "revoked_at")
        #expect(error.text.hasPrefix("postgres read failed: "))
        #expect(!error.text.contains("not a date"), "the stored value never reaches the error text")
    }

    @Test func aFingerprintThatIsNot32BytesRaises() throws {
        for count in [31, 33, 0] {
            guard let error = Self.corruption({
                try decodeCell(Self.cell(Array(repeating: 7, count: count), .bytea), type: .fingerprint,
                               table: "fp_items", column: "fp")
            }) else { continue }
            #expect(error.text == "postgres read failed: fingerprint is \(count) bytes, not 32")
        }
        let exact = try decodeCell(Self.cell(Array(repeating: 0, count: 32), .bytea), type: .fingerprint,
                                   table: "fp_items", column: "fp")
        #expect(exact == .fingerprint(Fingerprint256(block0: 0, block1: 0, block2: 0, block3: 0)))
    }

    @Test func aServerTypeTheDeclaredTypeCannotDecodeRaises() {
        // A BIGINT where the declared type reads a BOOLEAN. (PostgresNIO widens
        // an INT4 into Int64, so that pair is not a mismatch.)
        guard let error = Self.corruption({
            try decodeCell(Self.cell([0, 0, 0, 0, 0, 0, 0, 1], .int8), type: .bool, table: "n_items", column: "n")
        }) else { return }
        #expect(error.column == "n")
        #expect(error.text.hasPrefix("postgres read failed: "))
    }

    /// PostgresNIO alone reads any server type as a String, takes any type as
    /// bytes, and widens INT4 into Int64. The reader accepts only the server
    /// types the decoders accept (`postgresServerTypes(readAs:)` names the
    /// one narrowing).
    @Test func aServerTypeOutsideTheAcceptedSetRaises() {
        let cases: [(PostgresDataType, [UInt8], ColumnType)] = [
            (.int4, [0, 0, 0, 1], .int),
            (.int8, [0, 0, 0, 0, 0, 0, 0, 1], .text),
            (.text, Array("abc".utf8), .blob),
            (.text, Array(repeating: 0x41, count: 32), .fingerprint),
            (.varchar, Array("00000000-0000-0000-0000-000000000000".utf8), .uuid),
            (.float4, [0x3f, 0x80, 0, 0], .float),
            (.timestamp, [0, 0, 0, 0, 0, 0, 0, 0], .timestamp),
            (.int8, [0, 0, 0, 0, 0, 0, 0, 1], .json),
        ]
        for (server, bytes, declared) in cases {
            guard let error = Self.corruption({
                try decodeCell(Self.cell(bytes, server), type: declared, table: "t", column: "c")
            }) else { continue }
            #expect(error.text == "postgres read failed: server type \(server) is not read as \(declared)",
                    "\(server) as \(declared)")
        }
    }

    @Test func jsonReadsFromJSONAndTextToo() throws {
        let doc = Array("{\"a\":1}".utf8)
        #expect(try decodeCell(Self.cell(doc, .json), type: .json, table: "t", column: "c") == .json(Data(doc)))
        #expect(try decodeCell(Self.cell(doc, .text), type: .json, table: "t", column: "c") == .json(Data(doc)))
    }

    /// A COUNT is BIGINT and never NULL: anything else raises
    /// `corruptStoredValue`, never reads as 0.
    @Test func aCountReadsOnlyAsANonNullBigint() throws {
        #expect(try decodeCount(Self.cell([0, 0, 0, 0, 0, 0, 0, 7], .int8), table: "t", column: "COUNT(*)") == 7)
        guard let null = Self.corruption({
            .int(try decodeCount(Self.cell(nil, .int8), table: "t", column: "COUNT(*)"))
        }) else { return }
        #expect(null.text == "postgres read failed: count is NULL")
        _ = Self.corruption({ .int(try decodeCount(Self.cell([0, 0, 0, 7], .int4), table: "t", column: "COUNT(*)")) })
    }

    @Test func jsonbReadsAsItsText() throws {
        let value = try decodeCell(Self.cell([1] + Array("{\"a\":1}".utf8), .jsonb), type: .json,
                                   table: "j_items", column: "doc")
        #expect(value == .json(Data("{\"a\":1}".utf8)))
    }

    // MARK: - Unit: the JSON bind

    @Test func jsonBindsAsJSONBVersionOneThenTheText() throws {
        let bind = try PostgresJSONB(Data("{\"k\":\"é\"}".utf8))
        #expect(bind.wireBytes == Data([1] + Array("{\"k\":\"é\"}".utf8)))
        #expect(PostgresJSONB.psqlType == .jsonb)
        #expect(PostgresJSONB.psqlFormat == .binary)
    }

    @Test func jsonThatIsNotUTF8IsRefusedNeverReplaced() {
        do {
            _ = try makeBindings([.json(Data([0x7b, 0xff, 0x7d]))])
            Issue.record("JSON that is not UTF-8 must not bind")
        } catch StorageError.backendError(let text) {
            #expect(text.hasPrefix("json value is not UTF-8"))
        } catch {
            Issue.record("expected backendError, got \(error)")
        }
    }
}
