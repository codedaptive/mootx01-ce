// HTTPReadAPI+OriginSuffix.swift
//
// The port-suffix rule shared by the Origin gate (`isOriginAllowed`) and the
// Host gate (`isLoopbackHost`).

extension HTTPReadAPI {
    /// True if `suffix` is the remainder after a loopback name in an Origin or a
    /// Host value: either empty (bare name) or `:` followed by one or more ASCII
    /// digits (port).
    ///
    /// ASCII only, checked on UTF-8 bytes. `Character.isNumber` also accepts
    /// non-ASCII numerics (Arabic-Indic digits, superscripts), which the Rust port's
    /// `is_ascii_digit` refuses, so the two ports would disagree on the same header.
    /// Every non-ASCII character encodes with a byte at or above `0x80`, which the
    /// `0x30...0x39` range refuses.
    static func isValidOriginSuffix(_ suffix: String) -> Bool {
        if suffix.isEmpty { return true }
        guard suffix.first == ":" else { return false }
        let port = suffix.dropFirst()
        return !port.isEmpty && port.utf8.allSatisfy { $0 >= 0x30 && $0 <= 0x39 }
    }
}
