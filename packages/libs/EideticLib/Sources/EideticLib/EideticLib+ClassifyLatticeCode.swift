// EideticLib+ClassifyLatticeCode.swift

extension EideticLib {

    /// Classifies a string against the FDC code grammar without
    /// resolving it. Returns `.malformed` if the grammar check fails,
    /// `.known` if the code is in `knownCodes`, and `.pending` otherwise.
    /// Pending codes round-trip intact and stay pending until a caller
    /// adds them to its known set.
    ///
    /// EideticLib does not hold the canon. The caller supplies `knownCodes`.
    public static func classifyLatticeCode(
        _ code: String,
        knownCodes: Set<String> = []
    ) -> LatticeCodeState {
        guard LatticeCodeGrammar.isWellFormed(code) else {
            return .malformed(code)
        }
        if knownCodes.contains(code) {
            return .known(code)
        }
        return .pending(code)
    }
}
