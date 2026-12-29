import SubstrateKernel

extension Sensitivity {
    /// Fail-closed decode of the sensitivity field read from a whole
    /// provenance word: bits 30-35, the same field `Drawer.sensitivity` reads.
    ///
    /// The rule is `failClosed(raw:)`'s: 0 -> `.normal`, 16 -> `.elevated`,
    /// 32 -> `.restricted`, 48 -> `.secret`, any other raw -> `.secret`.
    ///
    /// The bit layout lives in LocusKit, so callers pass the word rather than
    /// extracting bits themselves. This function only decodes; callers decide
    /// admission from the decoded tier. `Drawer.sensitivity` is the neutral
    /// decode.
    ///
    /// The Rust twin is `Sensitivity::from_provenance_fail_closed`.
    public static func failClosed(provenance: Int64) -> Sensitivity {
        failClosed(raw: BitField.extractField(provenance, shift: 30, width: 6))
    }
}
