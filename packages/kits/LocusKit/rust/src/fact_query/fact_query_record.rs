use super::*;

#[derive(Debug, Clone, PartialEq)]
pub struct FactQueryRecord { pub fact: KGFact, pub canonical_value: KGFactCanonicalValue, pub source: FactSourceContext }
