import Foundation
import PersistenceKit
@testable import PersistenceKitInMemory
import SubstrateTypes
import Testing

struct SQLiteIntegerCastTests {
    @Test(arguments: [
        (TypedValue.null, Int64?.none),
        (.int(-42), .some(-42)),
        (.bitmap(15), .some(15)),
        (.bool(true), .some(1)),
        (.bool(false), .some(0)),
        (.hlc(HLC(packed: UInt64.max)), .some(-1)),
        (.float(3.9), .some(3)),
        (.float(-1.9), .some(-1)),
        (.float(1e20), .some(Int64.max)),
        (.float(-1e20), .some(Int64.min)),
        (.float(.infinity), .some(Int64.max)),
        (.float(-.infinity), .some(Int64.min)),
        (.float(.nan), nil),
        (.text("  -12abc"), .some(-12)),
        (.text("+7"), .some(7)),
        (.text("0x1A"), .some(0)),
        (.text("abc"), .some(0)),
        (.text("9999999999999999999999999"), .some(Int64.max)),
        (.text("-9999999999999999999999999"), .some(Int64.min)),
        (.blob(Data([0x31])), .some(1)),
        (.json(Data("-12x".utf8)), .some(-12)),
        (.fingerprint(Fingerprint256(block0: 0x0000000000613635, block1: 0, block2: 0, block3: 0)), .some(56)),
        (.uuid(UUID(uuid: (0x12, 0x34, 0x56, 0x78, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0))), .some(12345678)),
        (.timestamp(Date(timeIntervalSince1970: 0)), .some(1970)),
        (.array([.int(5)]), .some(0))
    ])
    func sqliteIntegerCastCases(_ vector: (TypedValue, Int64?)) {
        #expect(sqliteIntegerCast(vector.0) == vector.1)
    }
}
