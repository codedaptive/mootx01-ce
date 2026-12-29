use crate::SchemaUpgradeNotAdmitted;
use std::fmt;

impl fmt::Display for SchemaUpgradeNotAdmitted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("schema upgrade refused: not admitted by the upgrader; run mootx01 upgrade")
    }
}
