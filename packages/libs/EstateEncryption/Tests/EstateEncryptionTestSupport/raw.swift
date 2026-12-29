/// The bytes of `text` as an argument. A non-UTF-8 argument is built from raw bytes instead.
public func raw(_ text: String) -> [UInt8] {
    Array(text.utf8)
}
