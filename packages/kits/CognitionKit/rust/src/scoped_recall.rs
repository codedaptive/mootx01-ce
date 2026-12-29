//! The scoped-recall recipe (`moot_recall_scoped`): two inputs, two stages.
//!
//!   1. SCOPE. A short cue ("Bruno Petrov", "Miami", "the budget summit") is
//!      searched the ordinary way and its top hits are taken. The cue then
//!      seeds facts: the facts nearest it by fact vector, then the facts
//!      matching its text by BM25. The source memory of each seed fact joins
//!      (the estate's distilled knowledge about the cue points back at the
//!      cards it came from), then the memories that state each seed fact by
//!      span vector (fact match: cards that say the same thing whether or
//!      not they were its source). Every drawer a tunnel links to a hit or a
//!      fact source joins too. That set is the scope: the memories about the
//!      cue, the memories its facts came from or are stated in, and the
//!      memories the estate has tied to them. Membership comes from the cue,
//!      never from the question.
//!   2. SEARCH. The full question is then searched inside that scope only,
//!      through the same unionBest engine every ranked surface uses: the
//!      locus lane's candidates are exactly the scope (LocusKit loads the id
//!      set scope-first, LOCUSKIT_SPEC B-11b), the lexical lane ranks the scope's own
//!      drawers (the scope-first read, GENIUSLOCUSKIT_SPEC lane 2) and the
//!      span rerank runs over that head. Rank comes from the question.
//!
//! So a returned drawer passed two tests: it belongs to the cue's
//! neighbourhood, and its text answers the question. Nothing outside the
//! scope can rank; nothing inside ranks without matching the question. This
//! is the recall shape `moot_recall_connected` lacks: connected recall finds
//! the neighbourhood and ranks it by walk frequency, never re-reading the
//! text against the question.
//!
//! Layer discipline (COGNITIONKIT_SPEC § 7, B-1/B-2): the recipe sequences
//! two GLK recall verbs, the GLK fact reads (`facts_nearest`,
//! `facts_matching_text`, `memories_for_facts_at`) and the tunnel read; it owns
//! no math and no substrate state. Read-only (B-6, I-6).

mod run_scoped_recall;
mod scoped_default_fact_matches;
mod scoped_default_scope_hits;
mod scoped_default_seed_facts;
mod scoped_match;
mod scoped_tunnel_cap;

pub use run_scoped_recall::run_scoped_recall;
pub use scoped_default_fact_matches::SCOPED_DEFAULT_FACT_MATCHES;
pub use scoped_default_scope_hits::SCOPED_DEFAULT_SCOPE_HITS;
pub use scoped_default_seed_facts::SCOPED_DEFAULT_SEED_FACTS;
pub use scoped_match::ScopedMatch;
pub use scoped_tunnel_cap::SCOPED_TUNNEL_CAP;
