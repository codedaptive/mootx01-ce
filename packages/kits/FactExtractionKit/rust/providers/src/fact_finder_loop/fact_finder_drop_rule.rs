//! `FactFinderDropRule`: the score a trim's drop is measured from.
/// The score a trim's drop is measured from: the previous kept step's, or the peak's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactFinderDropRule {
    Step,
    Peak,
}
