import Testing

extension TimestampRangeVectorTests {
    // MARK: - Decode: refused, not an integer

    @Test("decodeRefusesHalfSecond: 1000.5 is refused as not an integer")
    func decodeRefusesHalfSecond() {
        expectDecodeRefusal("1000.5", containing: RefusalMessage.notInteger)
    }

    @Test("decodeRefusesOnePointFive: 1.5 is refused as not an integer")
    func decodeRefusesOnePointFive() {
        expectDecodeRefusal("1.5", containing: RefusalMessage.notInteger)
    }

    @Test("decodeRefusesNegativeHalf: -0.5 is refused as not an integer")
    func decodeRefusesNegativeHalf() {
        expectDecodeRefusal("-0.5", containing: RefusalMessage.notInteger)
    }

    /// Above 2^52 the Double spacing is 1, so this literal lies halfway between two
    /// integers. A float read rounds it to 4503599627370498. The exact rule refuses it.
    @Test("decodeRefusesOddHalfAbove2p52: 4503599627370497.5 is refused, not rounded to 4503599627370498")
    func decodeRefusesOddHalfAbove2p52() {
        expectDecodeRefusal("4503599627370497.5", containing: RefusalMessage.notInteger)
    }

    /// The same halfway point as above, on the even side. A float read rounds it to
    /// 4503599627370496, and the exact rule refuses it.
    @Test("decodeRefusesEvenHalfAt2p52: 4503599627370496.5 is refused, not rounded to 4503599627370496")
    func decodeRefusesEvenHalfAt2p52() {
        expectDecodeRefusal("4503599627370496.5", containing: RefusalMessage.notInteger)
    }

    @Test("decodeRefusesHalfAboveUpperBound: 9007199254740992.5 is refused as not an integer")
    func decodeRefusesHalfAboveUpperBound() {
        expectDecodeRefusal("9007199254740992.5", containing: RefusalMessage.notInteger)
    }

    /// The mantissa is 45035996273704965 and the exponent is -1, so the value is
    /// 4503599627370496.5. The fraction is only visible in the exact digits.
    @Test("decodeRefusesExponentFraction: 45035996273704965e-1 is refused as not an integer")
    func decodeRefusesExponentFraction() {
        expectDecodeRefusal("45035996273704965e-1", containing: RefusalMessage.notInteger)
    }

    /// The last digit is past any float's precision here, so only the exact digits
    /// show the fraction.
    @Test("decodeRefusesTinyFraction: 1000.0000000000000001 is refused as not an integer")
    func decodeRefusesTinyFraction() {
        expectDecodeRefusal("1000.0000000000000001", containing: RefusalMessage.notInteger)
    }

    @Test("decodeRefusesFortyDigitFraction: a fraction of thirty-six zeros and a one is refused as not an integer")
    func decodeRefusesFortyDigitFraction() {
        expectDecodeRefusal("1000." + String(repeating: "0", count: 36) + "1",
                            containing: RefusalMessage.notInteger)
    }

    /// The exponent -127 is at the limit, so the step that refuses is the integer step.
    @Test("decodeRefusesFractionAtExponentLimit: 1e-127 is refused as not an integer")
    func decodeRefusesFractionAtExponentLimit() {
        expectDecodeRefusal("1e-127", containing: RefusalMessage.notInteger)
    }
}
