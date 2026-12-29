use super::{FactLevelKind, FactLevelMap, FactLevelRule, FACT_QUALITY_DEFAULT_LEVEL, FACT_QUALITY_LEVELS};
use crate::fact_router::FactRouterConfig;
use std::collections::BTreeMap;

/// Where each kind's rule came from for one estate's levels. Swift:
/// `FactLevelResolution`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactLevelResolution {
    /// Every template of every group, in name order.
    pub kinds: Vec<FactLevelKind>,
    /// Group → template → the rule applied; a template not here keeps its cut.
    pub rules: BTreeMap<String, BTreeMap<String, FactLevelRule>>,
}

impl FactLevelResolution {
    /// No map: every kind asked at its level and none applied.
    pub fn unmapped(levels: &BTreeMap<String, u8>, config: &FactRouterConfig) -> Self {
        Self::resolve(None, levels, config)
    }

    pub(super) fn resolve(map: Option<&FactLevelMap>, levels: &BTreeMap<String, u8>, config: &FactRouterConfig) -> Self {
        let mut kinds = Vec::new();
        let mut rules: BTreeMap<String, BTreeMap<String, FactLevelRule>> = BTreeMap::new();
        let empty = BTreeMap::new();
        for (name, group) in &config.groups {
            for template in &group.templates {
                let asked = levels.get(template).copied().filter(|l| FACT_QUALITY_LEVELS.contains(l)).unwrap_or(FACT_QUALITY_DEFAULT_LEVEL);
                let by_level = map.and_then(|m| m.kinds.get(template)).unwrap_or(&empty);
                let applied = FACT_QUALITY_LEVELS.iter().copied().skip_while(|l| *l != asked).find(|l| by_level.contains_key(l));
                if let Some(level) = applied {
                    rules.entry(name.clone()).or_default().insert(template.clone(), by_level[&level].clone());
                }
                kinds.push(FactLevelKind { kind: template.clone(), requested: asked, applied });
            }
        }
        kinds.sort_by(|a, b| a.kind.cmp(&b.kind));
        Self { kinds, rules }
    }

    /// The kinds whose applied level is not the one asked for.
    pub fn fallbacks(&self) -> Vec<&FactLevelKind> {
        self.kinds.iter().filter(|k| k.applied != Some(k.requested)).collect()
    }

    /// `<kind> <asked> -> <applied>` or `<kind> <asked> -> bins cut` per
    /// fallback, joined by `, `; `none` when there is none. Swift: `fallbackText`.
    pub fn fallback_text(&self) -> String {
        let parts: Vec<String> = self
            .fallbacks()
            .iter()
            .map(|k| format!("{} {} -> {}", k.kind, k.requested, k.applied.map_or("bins cut".to_string(), |l| l.to_string())))
            .collect();
        if parts.is_empty() { "none".into() } else { parts.join(", ") }
    }

    /// `<kind>=<level>` or `<kind>=bins` for each kind whose applied rule
    /// (a rule, or none: the bins cut) differs from `other`'s, joined by `,`;
    /// empty when none does. Two levels with equal rules are no difference.
    /// Swift: `appliedDifference(from:)`.
    pub fn applied_difference(&self, other: &FactLevelResolution) -> String {
        let theirs = other.applied_rules();
        self.applied_rules()
            .into_iter()
            .filter(|(kind, rule)| theirs.get(kind) != Some(rule))
            .map(|(kind, _)| {
                let applied = self.kinds.iter().find(|k| k.kind == kind).and_then(|k| k.applied);
                format!("{kind}={}", applied.map_or("bins".to_string(), |l| l.to_string()))
            })
            .collect::<Vec<_>>()
            .join(",")
    }

    /// Kind → the rule applied, `None` for the bins cut, over every group (a
    /// template is in exactly one group: `FactRouterConfig::parse` refuses it
    /// in two).
    fn applied_rules(&self) -> BTreeMap<String, Option<&FactLevelRule>> {
        self.kinds.iter().map(|kind| (kind.kind.clone(), self.rules.values().find_map(|by_t| by_t.get(&kind.kind)))).collect()
    }
}
