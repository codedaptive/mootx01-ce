use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::ComputeUnit;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WinMlPlugin {
    pub(crate) name: &'static str,
    pub(crate) library_path: PathBuf,
    pub(crate) unit: ComputeUnit,
    pub(crate) options: BTreeMap<String, String>,
}
