// `ConflictFinding`: one proven-or-notable finding with its redaction ceiling.

use substrate_ml::conflict_projection::ConflictOutcome;

/// One proven-or-notable finding with the redaction input the renderer needs: the
/// MAX sensitivity across both endpoints, counting each endpoint's own
/// KGFact as well as the drawer it was extracted from (M0 §8 — the report
/// ceiling is the max of sources; rendering applies grants).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConflictFinding {
    pub outcome: ConflictOutcome,
    /// Raw adjective-sensitivity of the most sensitive input to the pair:
    /// either endpoint's KGFact or either endpoint's source drawer. A
    /// fact carries its own sensitivity axis, independent of the drawer
    /// it came from, so a Restricted fact filed against a Normal drawer
    /// redacts the finding here. Any input whose sensitivity could not be
    /// resolved counts as the MAXIMUM tier (`Secret`), never as normal —
    /// see `run_sweep`'s `ceiling` closure for why this direction is the
    /// safe one.
    pub sensitivity_ceiling_raw: i64,
}
