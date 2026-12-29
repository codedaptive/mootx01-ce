#if os(macOS) && canImport(CoreAI)
extension CoreAITinyPackage {
    public static let missingPrecisionReason = "the Core AI Tiny's precision is unknown: set "
        + "fact_extraction.coreai_precision to q8 or q4, or give the .aimodel name a -q8 or -q4 segment"
}
#endif
