extension EstateEncryptionMigrator {
    /// A table name read from `sqlite_master`, compared, hashed and ordered by
    /// its UTF-8 bytes. Swift `String` equality is Unicode canonical
    /// equivalence: `"\u{E9}" == "e\u{301}"` is true, yet SQLite keeps those
    /// two spellings as two tables. Keyed by `String`, the gate's count map
    /// would merge them, count one twice and never count the other, so a copy
    /// that emptied it would still match. Bytes are the identity SQLite uses,
    /// and the order is the byte order `ORDER BY name` returns.
    public struct TableName: Hashable, Comparable, Sendable, CustomStringConvertible,
        ExpressibleByStringLiteral
    {
        /// The name as text, byte for byte as read.
        public let text: String

        /// A name from its text; the text's UTF-8 bytes are its identity.
        public init(_ text: String) { self.text = text }

        /// A name from a literal, for fixed names and tests.
        public init(stringLiteral value: String) { self.text = value }

        /// Equal when the UTF-8 bytes are equal.
        public static func == (lhs: TableName, rhs: TableName) -> Bool {
            lhs.text.utf8.elementsEqual(rhs.text.utf8)
        }

        /// Hashes the UTF-8 bytes, consistent with `==`.
        public func hash(into hasher: inout Hasher) {
            hasher.combine(Array(text.utf8))
        }

        /// Byte-wise lexicographic order.
        public static func < (lhs: TableName, rhs: TableName) -> Bool {
            lhs.text.utf8.lexicographicallyPrecedes(rhs.text.utf8)
        }

        /// The name as text.
        public var description: String { text }
    }
}
