import Testing

extension TimestampRangeVectorTests {
    // MARK: - Decode: refused, out of range

    @Test("decodeRefusesUpperBoundPlusOne: 9007199254740993 is refused as out of range")
    func decodeRefusesUpperBoundPlusOne() {
        expectDecodeRefusal("9007199254740993", containing: RefusalMessage.outOfRange)
    }

    @Test("decodeRefusesLowerBoundMinusOne: -9007199254740993 is refused as out of range")
    func decodeRefusesLowerBoundMinusOne() {
        expectDecodeRefusal("-9007199254740993", containing: RefusalMessage.outOfRange)
    }

    @Test("decodeRefusesUpperBoundPlusOneFloatForm: 9007199254740993.0 is refused as out of range")
    func decodeRefusesUpperBoundPlusOneFloatForm() {
        expectDecodeRefusal("9007199254740993.0", containing: RefusalMessage.outOfRange)
    }

    @Test("decodeRefusesLowerBoundMinusOneFloatForm: -9007199254740993.0 is refused as out of range")
    func decodeRefusesLowerBoundMinusOneFloatForm() {
        expectDecodeRefusal("-9007199254740993.0", containing: RefusalMessage.outOfRange)
    }

    @Test("decodeRefusesInt64Max: 9223372036854775807 is refused as out of range")
    func decodeRefusesInt64Max() {
        expectDecodeRefusal("9223372036854775807", containing: RefusalMessage.outOfRange)
    }

    @Test("decodeRefusesInt64Min: -9223372036854775808 is refused as out of range")
    func decodeRefusesInt64Min() {
        expectDecodeRefusal("-9223372036854775808", containing: RefusalMessage.outOfRange)
    }

    @Test("decodeRefusesBelowInt64Min: -9223372036854775809 is refused as out of range")
    func decodeRefusesBelowInt64Min() {
        expectDecodeRefusal("-9223372036854775809", containing: RefusalMessage.outOfRange)
    }

    @Test("decodeRefusesInt64MaxFloatForm: 9223372036854775807.0 is refused as out of range")
    func decodeRefusesInt64MaxFloatForm() {
        expectDecodeRefusal("9223372036854775807.0", containing: RefusalMessage.outOfRange)
    }

    @Test("decodeRefuses2p63: 9223372036854775808 is refused as out of range")
    func decodeRefuses2p63() {
        expectDecodeRefusal("9223372036854775808", containing: RefusalMessage.outOfRange)
    }

    @Test("decodeRefuses2p64: 18446744073709551616 is refused as out of range")
    func decodeRefuses2p64() {
        expectDecodeRefusal("18446744073709551616", containing: RefusalMessage.outOfRange)
    }

    @Test("decodeRefusesLargestDoubleBelow2p63: 9223372036854774784 is refused as out of range")
    func decodeRefusesLargestDoubleBelow2p63() {
        expectDecodeRefusal("9223372036854774784", containing: RefusalMessage.outOfRange)
    }

    /// 1e19 is a whole number past 2^53, so the range step refuses it. The integer
    /// step passes first, because the value has no fraction.
    @Test("decodeRefuses1e19: 1e19 is refused as out of range")
    func decodeRefuses1e19() {
        expectDecodeRefusal("1e19", containing: RefusalMessage.outOfRange)
    }

    /// 1e127 is whole, so the integer step passes, and the range step refuses it by
    /// digit count (128 digits).
    @Test("decodeRefusesIntegralAtExponentLimit: 1e127 is refused as out of range")
    func decodeRefusesIntegralAtExponentLimit() {
        expectDecodeRefusal("1e127", containing: RefusalMessage.outOfRange)
    }
}
