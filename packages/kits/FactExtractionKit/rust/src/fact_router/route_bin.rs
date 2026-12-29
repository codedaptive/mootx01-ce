use super::{FactRouterGroup, FactRouterThresholdMode};
use std::collections::BTreeMap;

/// Bin and sort value of one candidate, or `None` when it is not sent; the
/// highest bin it qualifies for is its only bin, and a template outside the
/// group is not a candidate. `bytes` gives every variant of the group (a
/// missing one scores 0). Swift: `FactFinderRouter.bin`.
pub fn route_bin(
    template: &str,
    bytes: &BTreeMap<String, u8>,
    group: &FactRouterGroup,
    mode: FactRouterThresholdMode,
) -> Option<(u8, i64)> {
    // The group's own templates all have a trusted variant, a cut and, when the group has curves, a table,
    // by `FactRouterGroup::new`.
    let trusted = group.trusted.get(template)?;
    let alternatives = group.variants.iter().filter(|v| *v != trusted);
    let byte = |v: &String| bytes.get(v).copied().unwrap_or(0);
    let st = byte(trusted);
    match mode {
        FactRouterThresholdMode::Bins => {
            // A level rule replaces the template's cut: accept at A >= tA, or at A >= bA with a weak variant at
            // its tB. The bins and their order are the cut's, so a rule naming the trusted variant at its cut,
            // bA 0 and every alternative at its cut routes exactly as the cut does. A rule with no weak variant
            // ("A alone", bA == tA) has no margin: bin 2 at A >= tA, else no candidate.
            if let Some(rule) = group.level_rules.get(template) {
                let a = byte(&rule.strong);
                let margin = rule.t_b.iter().filter(|(v, t)| byte(v) >= **t).map(|(v, t)| byte(v) as i64 - *t as i64).max();
                if a >= rule.t_a {
                    return Some((if margin.is_none() { 2 } else { 1 }, a as i64));
                }
                return if a >= rule.b_a { margin.map(|m| (3, m)) } else { None };
            }
            let cut = |v: &String| group.cut_bytes[v][template];
            let margins: Vec<i64> = alternatives
                .filter_map(|a| (byte(a) >= cut(a)).then(|| byte(a) as i64 - cut(a) as i64))
                .collect();
            if st >= cut(trusted) {
                return Some((if margins.is_empty() { 2 } else { 1 }, st as i64));
            }
            margins.into_iter().max().map(|m| (3, m))
        }
        FactRouterThresholdMode::Curves => {
            // A group without curves never routes in curves mode: `FactRouterConfig::parse` refuses that
            // pairing, and a caller building a group by hand gets no candidate rather than a panic.
            let curves = group.curves.as_ref()?;
            let l = |v: &String| curves.tables[v][template][byte(v) as usize] as i64;
            let (k, k_floor) = (curves.k as i64, curves.k_floor as i64);
            let lt = l(trusted);
            let alternatives: Vec<&String> = alternatives.collect();
            let agreement = alternatives
                .iter()
                .filter_map(|a| {
                    let la = l(a);
                    (lt >= k_floor && la >= k_floor && lt + la >= k).then_some(lt + la)
                })
                .max();
            if let Some(best) = agreement {
                return Some((1, best));
            }
            if lt >= k {
                return Some((2, lt));
            }
            alternatives.iter().map(|a| l(a)).filter(|v| *v >= k).max().map(|v| (3, v))
        }
    }
}
