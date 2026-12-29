//! Compare-script selection for the model-free acceptance configuration tests.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The compare script selected from the injected acceptance environment.
pub struct AcceptanceEnvironment {
    /// Nonempty `KGF_ACCEPTANCE_COMPARE`, else the configured lab's script;
    /// `None` when neither is configured or the selected path is not a file.
    pub compare_script: Option<PathBuf>,
}

impl AcceptanceEnvironment {
    /// Select the compare script from `environment`, reporting why it is skipped.
    pub fn read(environment: &BTreeMap<String, String>) -> Self {
        let path = |name: &str| environment.get(name).filter(|v| !v.is_empty()).map(PathBuf::from);
        // Select before checking existence so an invalid explicit override is
        // reported rather than silently replaced by the lab's script.
        let compare = path("KGF_ACCEPTANCE_COMPARE")
            .or_else(|| path("KGF_MODEL_LAB").map(|lab| lab.join("extractor/acceptance_compare.py")));
        let skip = match compare.as_deref() {
            Some(compare) => compare_skip_line(compare),
            None => Some("kgf_acceptance: acceptance_compare.py skipped: set KGF_ACCEPTANCE_COMPARE or KGF_MODEL_LAB".into()),
        };
        if let Some(line) = &skip {
            eprintln!("{line}");
        }
        Self { compare_script: compare.filter(|_| skip.is_none()) }
    }
}

/// The skip line when `compare` is not a regular file; `None` for a file.
pub fn compare_skip_line(compare: &Path) -> Option<String> {
    (!compare.is_file()).then(|| format!(
        "kgf_acceptance: acceptance_compare.py skipped: no file at {} (set KGF_ACCEPTANCE_COMPARE)", compare.display()))
}
