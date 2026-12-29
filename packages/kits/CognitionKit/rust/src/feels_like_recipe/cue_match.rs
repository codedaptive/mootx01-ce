/// One matched memory and its partial-cue score.
#[derive(Debug, Clone, PartialEq)]
pub struct CueMatch {
    pub id: String,
    pub score: f64,
}
