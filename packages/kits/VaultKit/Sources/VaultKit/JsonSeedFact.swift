/// One validated fact from the seed file's `facts` array. `recordID` is
/// guaranteed by the validator to resolve to a record id in the same file.
public struct JsonSeedFact: Sendable, Equatable {
    public var subject: String
    public var predicate: String
    public var object: String
    public var recordID: String
}
