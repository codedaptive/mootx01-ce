/// One string key for a list of text parts: each part written as its UTF-8
/// byte length in decimal, a colon, then the part, concatenated in order with
/// no separator.
///
/// The lengths fix where each part starts and ends, so no character inside a
/// part can move a boundary. Rust's `signature_key` builds the identical bytes.
/// Callers' dedup sets hold the key's UTF-8 bytes, so two keys match only when
/// every part is byte-equal, as in Rust; Swift `String ==` would treat
/// canonically equivalent parts (NFC and NFD) as equal.
/// Used by `DrawerMapping.tunnelSignature` and `PalaceBridge.kgTripleSignature`.
func signatureKey(_ parts: [String]) -> String {
    parts.map { "\($0.utf8.count):\($0)" }.joined()
}
