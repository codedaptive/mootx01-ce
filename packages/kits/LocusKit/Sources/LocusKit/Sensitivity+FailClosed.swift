import Foundation

extension Sensitivity {
    /// Fail-closed decode of the 6-bit sensitivity raw (provenance bits
    /// 30-35), for access and visibility gates. Callers holding the whole
    /// provenance word use `failClosed(provenance:)`.
    ///
    /// The rule: 0 -> `.normal`, 16 -> `.elevated`, 32 -> `.restricted`,
    /// 48 -> `.secret`; every other raw (an undeclared value in 0...63, a
    /// negative, or a value above 63) -> `.secret`.
    ///
    /// This is distinct from the neutral decode, `Drawer.sensitivity` /
    /// `Sensitivity(rawValue:) ?? .normal`, which maps undeclared raws to
    /// `.normal`. Callers decide admission from the decoded tier; this
    /// function only decodes.
    ///
    /// The Rust twin is `Sensitivity::from_raw_fail_closed`.
    public static func failClosed(raw: Int64) -> Sensitivity {
        switch raw {
        case 0: .normal
        case 16: .elevated
        case 32: .restricted
        case 48: .secret
        // An undeclared raw means the bits are corrupt or from an unknown
        // writer; a gate must not widen access on bad data, so it decodes to
        // the most restrictive tier rather than `.normal`.
        default: .secret
        }
    }
}
