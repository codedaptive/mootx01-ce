// WordClass+PoolTag.swift

extension WordClass {
    /// The uppercase Penn-style tag string used in the pool wire
    /// format (cookbook §2.3): `.noun`→`"NOUN"`, `.verb`→`"VERB"`,
    /// `.other`→`"OTHER"`.
    var poolTag: String {
        switch self {
        case .noun: return "NOUN"
        case .verb: return "VERB"
        case .other: return "OTHER"
        }
    }
}
