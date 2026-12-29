/// A labelled key argument for a refusal table. The bytes go to the binary as they are, so an
/// empty, multibyte or non-UTF-8 key arrives exactly as written.
public struct KeyVector {
    public let label: String
    public let key: [UInt8]

    public init(_ label: String, _ key: String) {
        self.label = label
        self.key = raw(key)
    }

    public init(_ label: String, bytes: [UInt8]) {
        self.label = label
        self.key = bytes
    }
}
