use lattice_lib::lattice_scoring::LatticeScoreResult;

pub(crate) struct LatticeScoreScored {
    pub(crate) results: Vec<LatticeScoreResult>,
    pub(crate) gave_way: bool,
    pub(crate) error: Option<(usize, String)>,
}
