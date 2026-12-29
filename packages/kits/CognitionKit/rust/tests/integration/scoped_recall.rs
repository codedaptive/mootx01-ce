//! Gate for the scoped-recall recipe (COGNITIONKIT_SPEC § 4.8, Scoped recall).
//!
//! First fixture: four drawers share the question's words. One carries the
//! cue, one is tunnelled to it, one is the source of a fact the cue reaches
//! by BM25 (no encoder, so the fact-vector read seeds nothing). The recipe
//! must return exactly those three, tagged by how each entered the scope,
//! and nothing from outside the neighbourhood however well it matches the
//! question.
//!
//! Second fixture: a memory shares no word with the cue, is no fact's
//! source and has no tunnel; it enters the scope only because
//! `memories_for_facts_at` finds it stating a seed fact, and comes back tagged
//! `fact-match`. Twin of Swift `ScopedRecallTests`.
//!
//! Third fixture: an estate with drawers and a fact but no Corpus. The cue
//! has no corpus hits, so the fact source alone seeds the scope, tagged
//! `fact`; a newer drawer sharing the question's words and reached by no
//! fact stays out. Twin of Swift `noCorpusScopeComesFromFacts`.

mod support;

mod cue_neighbourhood;
mod no_corpus_scope;
mod seed_fact_memories;
