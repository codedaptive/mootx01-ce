//! `FactFinderPackage` at the estate's quality levels, and the report of them.
use super::support::level_map_refusal_text;
use super::{FactFinder, FactFinderPackage};
use fact_extraction_kit::{FactLevelMap, FactLevelResolution, FactRouterConfig, FactRouterThresholdMode};
use std::collections::BTreeMap;

impl FactFinderPackage {
    /// This package routing at the estate's quality levels: kind → level (a
    /// kind not named, or named at a level outside `FACT_QUALITY_LEVELS`, is
    /// at the default). Each kind takes the level map's rule at its level, else
    /// at the next looser level with one, else keeps its bins cut. The package
    /// as loaded routes at the default level for every kind. Swift:
    /// `applyingQualityLevels`.
    pub fn with_quality_levels(mut self, levels: &BTreeMap<String, u8>) -> Result<Self, String> {
        let resolution = Self::resolution(self.level_map.as_ref(), levels, &self.router);
        self.finders = Self::routed(std::mem::take(&mut self.finders), &resolution, &self.router)?;
        self.quality_levels = resolution;
        Ok(self)
    }

    /// The log and status text of the quality levels in force (Swift:
    /// `qualityLevelReport`): see `quality_level_report_for`.
    pub fn quality_level_report(&self) -> String {
        Self::quality_level_report_for(self.level_map.as_ref(), self.router.mode, &self.quality_levels)
    }

    /// `no level map (every kind keeps its bins cut)`, `not applied (curves
    /// mode)`, or `fallback <FactLevelResolution::fallback_text>`; the status
    /// read calls it without loading the members.
    pub fn quality_level_report_for(level_map: Option<&FactLevelMap>, mode: FactRouterThresholdMode, resolution: &FactLevelResolution) -> String {
        if level_map.is_none() {
            return "no level map (every kind keeps its bins cut)".into();
        }
        if mode != FactRouterThresholdMode::Bins {
            return "not applied (curves mode)".into();
        }
        format!("fallback {}", resolution.fallback_text())
    }

    /// The kinds whose applied rule differs from the default levels'
    /// (`FactLevelResolution::applied_difference`); empty when the estate's
    /// levels route as the defaults do, or in curves mode. The selected
    /// extractor appends it to its execution identity. Swift: `qualityLevelIdentity`.
    pub fn quality_level_identity(&self) -> String {
        if self.router.mode == FactRouterThresholdMode::Bins {
            self.quality_levels.applied_difference(&self.default_quality_levels)
        } else {
            String::new()
        }
    }

    pub(super) fn resolution(level_map: Option<&FactLevelMap>, levels: &BTreeMap<String, u8>, router: &FactRouterConfig) -> FactLevelResolution {
        match level_map {
            Some(map) => map.resolve(levels, router),
            None => FactLevelResolution::unmapped(levels, router),
        }
    }

    /// The finders with each router the config's group carrying the
    /// resolution's rules in bins mode, the config's group in curves mode.
    pub(super) fn routed(finders: Vec<FactFinder>, resolution: &FactLevelResolution, router: &FactRouterConfig) -> Result<Vec<FactFinder>, String> {
        finders
            .into_iter()
            .map(|mut finder| {
                let rules = match router.mode {
                    FactRouterThresholdMode::Bins => resolution.rules.get(&finder.name).cloned().unwrap_or_default(),
                    FactRouterThresholdMode::Curves => BTreeMap::new(),
                };
                finder.router = router.groups[&finder.name].applying(rules).map_err(|_| level_map_refusal_text())?;
                Ok(finder)
            })
            .collect()
    }
}
