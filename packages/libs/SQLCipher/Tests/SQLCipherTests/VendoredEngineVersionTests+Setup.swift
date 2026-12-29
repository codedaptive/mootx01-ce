import Testing

extension VendoredEngineVersionTests {

    struct Row: Sendable, CustomTestStringConvertible {
        let name: String
        let header: String
        let amalgamation: String
        let expected: Result<VendoredEngineVersion, VendoredEngineVersion.LoadError>
        var testDescription: String { name }
    }

    static let goodHeader = """
        #define SQLITE_VERSION        "3.54.1"
        #define SQLITE_VERSION_NUMBER 3054001
        """
    static let goodAmalgamation = """
        #define CIPHER_VERSION_NUMBER 4.21.0
        #define CIPHER_VERSION_BUILD community
        """
}
