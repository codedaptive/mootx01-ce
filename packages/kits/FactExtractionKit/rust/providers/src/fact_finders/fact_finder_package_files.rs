//! `FactFinderPackage`'s pinned files: the level map and the finder loop parameters.
use super::support::sha256;
use super::{FactFinderPackage, FINDER_LOOP_FILE, LEVEL_MAP_FILE};
use crate::fact_finder_loop::FactFinderLoopParameters;
use fact_extraction_kit::{level_map_refusal, FactExtractionError, FactLevelMap, FactRouterConfig};
use std::path::Path;

impl FactFinderPackage {
    /// The package's `level-map.json` when its manifest pins one, checked
    /// against `router`; `None` when neither the pin nor the file is there. A
    /// file without a pin, or a pinned one that is unreadable, does not match
    /// or is invalid, is `level_map_refusal()`: an unpinned map is never routed
    /// unverified, nor silently skipped. Swift: `FactFinderPackage.levelMap(directory:pinned:router:)`.
    pub fn level_map(directory: &Path, pinned: Option<&str>, router: &FactRouterConfig) -> Result<Option<FactLevelMap>, FactExtractionError> {
        let path = directory.join(LEVEL_MAP_FILE);
        let Some(pinned) = pinned else {
            return if path.exists() { Err(level_map_refusal()) } else { Ok(None) };
        };
        let bytes = std::fs::read(&path).map_err(|_| level_map_refusal())?;
        if sha256(&bytes) != pinned {
            return Err(level_map_refusal());
        }
        let map = FactLevelMap::parse(&bytes)?;
        map.validate(router)?;
        Ok(Some(map))
    }

    /// The package's `finder_loop.json` when its manifest pins one; `None`
    /// without a pin, and then the file is not read. A pinned file that is
    /// unreadable or does not match is "invalid finder loop parameters"; one
    /// that does not parse carries `FactFinderLoopParameters::from_json`'s
    /// reason text.
    pub(super) fn finder_loop(directory: &Path, pinned: Option<&str>) -> Result<Option<FactFinderLoopParameters>, String> {
        let Some(pinned) = pinned else {
            return Ok(None);
        };
        let refusal = || "invalid finder loop parameters".to_string();
        let bytes = std::fs::read(directory.join(FINDER_LOOP_FILE)).map_err(|_| refusal())?;
        if sha256(&bytes) != pinned {
            return Err(refusal());
        }
        FactFinderLoopParameters::from_json(&bytes).map(Some).map_err(|error| match error {
            FactExtractionError::InvalidRequest(reason) => reason,
            _ => refusal(),
        })
    }
}
