//! `FactFinderPackage`: a validated `kgf-finders-v2` package and its seed members.
use super::{FactFinder, FactFinderMemberRef};
use crate::fact_finder_loop::FactFinderLoopParameters;
use fact_extraction_kit::{FactLevelMap, FactLevelResolution, FactRouterConfig, FactTemplateLibrary};
use std::path::PathBuf;

/// A validated `kgf-finders-v2` package. The layout, the rules and their
/// order are Swift's `FactFinderPackage` (first failure wins, each reason
/// naming its family): the top-level manifest ("invalid finder package
/// manifest", including `span_budget` outside 1..=2046), the template identity
/// ("selector template …") and library, the
/// router config ("invalid finder router"), the level map ("invalid finder
/// level map": present without a `level_map_sha256` pin, pinned but unreadable
/// or not matching, or invalid against the router), the finder loop ("invalid
/// finder loop parameters": pinned by `finder_loop_sha256` but unreadable or
/// not matching; a pinned file that fails `FactFinderLoopParameters::from_json`
/// carries that refusal's text; an unpinned file is not read), then per finder in name order the
/// labels ("invalid finder labels", "finder labels differ from templates"),
/// the router group's templates ("invalid finder router"), the variants and
/// their directories ("invalid finder members") and each seed member
/// ("invalid GLiClass finder member", "invalid Arctic finder member", including
/// an Arctic size list that cannot cover `span_budget` + 2). Member
/// files are hash-checked through each member's runtime descriptor.
#[derive(Clone, Debug)]
pub struct FactFinderPackage {
    pub directory: PathBuf,
    pub template_sha256: String,
    /// SHA-256 of `selector_manifest.json` (which pins `router_config.json`)
    /// and of `vocab.txt`: the router and the split live there, so the
    /// activation folds both into its identity.
    pub manifest_sha256: String,
    pub vocab_sha256: String,
    /// Content tokens per source span, in 1..=2046; absent in the manifest means 510.
    pub span_budget: usize,
    /// The verified flattened library.
    pub library: FactTemplateLibrary,
    /// In name order: `fact`, then `factoid`.
    pub finders: Vec<FactFinder>,
    /// The effective threshold mode (with its source) and the ceiling; its
    /// groups are the config's, without level rules.
    pub router: FactRouterConfig,
    /// The package's level map; `None` when it ships none.
    pub level_map: Option<FactLevelMap>,
    /// The finder loop's parameters from `finder_loop.json`; `None` when the
    /// manifest pins none.
    pub finder_loop: Option<FactFinderLoopParameters>,
    /// The quality levels routed: each kind's asked and applied level. In bins
    /// mode the finders' routers carry the applied rules; curves mode applies none.
    pub quality_levels: FactLevelResolution,
    /// The resolution at the default level for every kind, which the execution
    /// identity compares `quality_levels` against.
    pub default_quality_levels: FactLevelResolution,
}

impl FactFinderPackage {
    /// Every seed member, one per selector pass: finders in name order,
    /// variants in config order, seeds in manifest order.
    pub fn members(&self) -> Vec<FactFinderMemberRef<'_>> {
        self.finders
            .iter()
            .flat_map(|finder| {
                finder.variants.iter().flat_map(move |variant| {
                    variant.seeds.iter().map(move |seed| FactFinderMemberRef { finder, variant, seed })
                })
            })
            .collect()
    }
}
