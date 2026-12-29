//! commands/required_models/packages.rs — the required packages of one platform, from the built-in list.

use super::{parse, Package, REQUIRED_MODELS_TSV};

/// The required packages of `platform`, from the list built into this binary.
pub fn packages(platform: &str) -> Result<Vec<Package>, String> {
    Ok(parse(REQUIRED_MODELS_TSV)?.into_iter().filter(|p| p.platform == platform).collect())
}
