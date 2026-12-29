/// The odd-ones-out: drawer ids whose cohesion with the recalled set is
/// anomalously low, plus how many drawers were considered.
#[derive(Debug, Clone, PartialEq)]
pub struct ContradictionOutput {
    pub outliers: Vec<String>,
    pub considered: usize,
}
