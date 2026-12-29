/// One validated fact from the seed file's `facts` array. `record_id` is
/// guaranteed by the validator to resolve to a record id in the same file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonSeedFact {
    pub subject: String,
    pub predicate: String,
    pub object: String,
    pub record_id: String,
}
