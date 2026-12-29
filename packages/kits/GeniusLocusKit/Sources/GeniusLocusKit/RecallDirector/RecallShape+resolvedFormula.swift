extension RecallShape {
    /// The formula this shape selects, when it names a known one.
    public var resolvedFormula: RecallFormula? {
        formula.flatMap(RecallFormula.init(rawValue:))
    }
}
