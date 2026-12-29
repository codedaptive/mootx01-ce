// word_class/hmm_tag.rs — hmm_tag, the integer Viterbi tag of one lowercased token.

use super::{model, Obs, WordClass};

/// Hidden states in fixed index order (0=noun, 1=verb, 2=other). The order is
/// part of the contract: the Viterbi tie-break favours the lowest index.
const STATES: [WordClass; 3] = [WordClass::Noun, WordClass::Verb, WordClass::Other];

/// Tags a single lowercased token via integer Viterbi decode.
/// For one token this reduces to argmax over (initial + emission); ties
/// resolve to the lowest state index (strict `>` on the running best).
/// Weights come from the frozen checked-in artifact `HMMTaggerModel.json`
/// via `MODEL`.
pub fn hmm_tag(lowered: &str) -> WordClass {
    let m = model();
    let obs = observe(lowered) as usize;
    let mut best_state = 0usize;
    let mut best_score = m.initial_weights[0] + m.emission_weights[0][obs];
    for i in 1..STATES.len() {
        let score = m.initial_weights[i] + m.emission_weights[i][obs];
        if score > best_score {
            best_score = score;
            best_state = i;
        }
    }
    STATES[best_state]
}

/// Maps a token to its single morphological observation, in a fixed priority
/// order: non-alphabetic shape first, then most-specific suffix to least. The
/// ETL script replicates this order exactly when computing emission counts from
/// the training corpus.
fn observe(token: &str) -> Obs {
    if token.is_empty() || token.chars().any(|c| !c.is_alphabetic()) {
        return Obs::NonAlpha;
    }
    if token.ends_with("ing") {
        return Obs::SuffixIng;
    }
    if token.ends_with("tion") || token.ends_with("sion") {
        return Obs::SuffixTion;
    }
    if token.ends_with("ness") {
        return Obs::SuffixNess;
    }
    if token.ends_with("ment") {
        return Obs::SuffixMent;
    }
    if token.ends_with("ize") || token.ends_with("ise") {
        return Obs::SuffixIzeIse;
    }
    if token.ends_with("ate") {
        return Obs::SuffixAte;
    }
    if token.ends_with("ity") || token.ends_with("ty") {
        return Obs::SuffixItyTy;
    }
    if token.ends_with("ed") {
        return Obs::SuffixEd;
    }
    if token.ends_with("ly") {
        return Obs::SuffixLy;
    }
    if token.ends_with("er") || token.ends_with("or") || token.ends_with("ar") {
        return Obs::SuffixErOrAr;
    }
    Obs::Plain
}
