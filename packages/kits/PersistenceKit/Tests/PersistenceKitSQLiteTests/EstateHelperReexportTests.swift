import EstateEncryption
import PersistenceKit
import Testing

@Suite struct EstateHelperReexportTests {
    static let vectors: [(Unicode.Scalar, Bool)] = [
        ("\u{0000}", true),
        ("\u{001F}", true),
        ("\u{0020}", false),
        ("A", false),
        ("\u{007E}", false),
        ("\u{007F}", true),
        ("\u{009F}", true),
        ("\u{00A0}", false),
        ("\u{061C}", true),
        ("\u{200D}", false),
        ("\u{200E}", true),
        ("\u{200F}", true),
        ("\u{2028}", true),
        ("\u{2029}", true),
        ("\u{202A}", true),
        ("\u{202E}", true),
        ("\u{202F}", false),
        ("\u{2066}", true),
        ("\u{2069}", true),
        ("\u{206A}", false),
        ("\u{00E9}", false),
        ("\u{1F600}", false),
    ]

    @Test(arguments: vectors)
    func isEscapedInDisplayForwardsToEstateEncryption(_ vector: (Unicode.Scalar, Bool)) {
        let (scalar, expected) = vector
        #expect(PersistenceKit.isEscapedInDisplay(scalar) == expected)
        #expect(PersistenceKit.isEscapedInDisplay(scalar) == EstateEncryptionMigrator.isEscapedInDisplay(scalar))
    }
}
