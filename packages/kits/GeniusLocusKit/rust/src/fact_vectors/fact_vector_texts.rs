// fact_vectors/fact_vector_texts.rs — the two half texts the encoder sees for a fact.

use locus_kit::kg_fact::KGFact;
/// The texts the encoder sees, in `vector_index` order: the subject, then
/// the predicate and object joined by one space.
pub fn fact_vector_texts(fact: &KGFact) -> [String; 2] {
    [fact.subject.clone(), format!("{} {}", fact.predicate, fact.object)]
}
