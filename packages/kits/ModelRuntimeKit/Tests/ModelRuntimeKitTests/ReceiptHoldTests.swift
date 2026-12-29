import ModelRuntimeKitTestSupport
import Testing

struct ReceiptHoldTests {
    static let rows: [(String?, Duration?)] = [
        (nil, nil),
        ("", nil),
        ("0", nil),
        ("0.0", nil),
        ("1", .seconds(1)),
        ("1.5", .seconds(1) + .milliseconds(500)),
        ("600", .seconds(600)),
        ("600.0", .seconds(600)),
        ("600.000", .seconds(600)),
        ("600.000001", nil),
        ("600.0000000000000000001", nil),
        ("601", nil),
        ("-1", nil),
        ("+1", nil),
        ("1e2", nil),
        (" 1", nil),
        ("1 ", nil),
        ("inf", nil),
        ("nan", nil),
        ("0x10", nil),
        ("abc", nil),
        ("1.", nil),
        (".5", nil),
        ("\u{FF11}", nil),
        ("0.0000000001", nil),
        ("007", .seconds(7)),
        ("0.000000001", .nanoseconds(1)),
        ("1.9999999999", .seconds(1) + .nanoseconds(999_999_999)),
        ("599.999999999", .seconds(599) + .nanoseconds(999_999_999)),
        ("0000000000000000000000600", .seconds(600)),
        ("99999999999999999999999", nil),
        ("1.5.5", nil),
        ("1,5", nil),
    ]

    @Test(arguments: rows)
    func durationFromText(_ text: String?, _ expected: Duration?) {
        #expect(ReceiptHold.duration(from: text) == expected)
    }
}
