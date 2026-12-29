/// Nil when the optional string is nil or empty; the value otherwise.
/// Whitespace is kept: only the empty string is rejected. Used by
/// `DrawerMapping.makeCaptureFrame`, `PalaceBridge.resolveRoom` and
/// `PalaceBridge.buildChromaFrame`.
func nonEmpty(_ s: String?) -> String? {
    guard let s, !s.isEmpty else { return nil }
    return s
}
