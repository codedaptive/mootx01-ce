/// The one stderr line a malformed key produces. The bytes are exact: one line, one trailing
/// newline, no panic text, no SQL, and no echo of the key.
public let refusalLine = "convert: key-hex must be 64 hex digits (0-9, a-f, A-F)\n"
