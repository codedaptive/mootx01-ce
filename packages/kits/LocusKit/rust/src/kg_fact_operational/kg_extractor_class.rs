/// What kind of extractor produced this fact. Per spec § 5.6.
/// Contiguous encoding: 6 used, 10 reserved within the 4-bit field.
///
/// The cases form a rough rigour ladder — `Manual` is human-asserted,
/// `FoundationModel` is general-purpose LLM extraction,
/// `SpecializedModel` is a domain-tuned extractor, `RulesBased` is
/// deterministic pattern matching, `ImportedKG` is content lifted
/// from an external knowledge graph, and `Federated` is a fact
/// replicated from another estate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum KGExtractorClass {
    Manual = 0,
    FoundationModel = 1,
    SpecializedModel = 2,
    RulesBased = 3,
    ImportedKG = 4,
    Federated = 5,
}
