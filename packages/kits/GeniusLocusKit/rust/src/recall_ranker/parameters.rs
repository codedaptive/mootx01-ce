// parameters: resolves a formula's parameter table from its defaults, the manifest and the Shape.

use std::collections::HashMap;

use super::RecallFormula;

/// Resolve a formula's parameter table: the defaults, then the manifest's
/// table, then the Shape's, later layers overriding earlier.
pub fn parameters(formula: RecallFormula, manifest: &HashMap<String, f32>, shape: &HashMap<String, f32>) -> HashMap<String, f32> {
    let mut table = formula.default_parameters();
    for (k, v) in manifest { table.insert(k.clone(), *v); }
    for (k, v) in shape { table.insert(k.clone(), *v); }
    table
}
