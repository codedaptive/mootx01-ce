// codechi:test zit
use super::support::{env, file, texts, wing_id, NOW};

/// An import tail rebuilds a wing whose lexicon was current before the
/// import wrote into it, and never asks the currency test.
#[test]
fn import_tail_never_reports_a_touched_wing_current() {
    let mut env = env();
    let mut ids = Vec::new();
    for wing in 0..3 { ids.extend(file(&mut env, &format!("wing-{wing}"), "notes", &texts(&format!("w{wing}"), 4))); }
    env.coordinator.rebuild_derived_signals(&env.handle, Some(&ids), None, &["lexicon".into()], false, None, NOW).unwrap();
    let again = env.coordinator.rebuild_derived_signals(&env.handle, Some(&ids), None,
        &["lexicon".into()], false, Some(16), NOW).unwrap();
    assert!(again.current_lexicon_wings.is_empty());
    assert_eq!(again.lexicon_wings.len(), 3);
}

/// With no limit (manual reindex) every touched wing is built inline.
#[test]
fn rebuild_without_a_limit_builds_every_touched_wing() {
    let mut env = env();
    let mut ids = Vec::new();
    for wing in 0..4 { ids.extend(file(&mut env, &format!("wing-{wing}"), "notes", &texts(&format!("w{wing}"), 4))); }
    let report = env.coordinator.rebuild_derived_signals(&env.handle, Some(&ids), None,
        &["lexicon".into()], false, None, NOW).unwrap();
    assert!(report.lexicon_wings.len() == 4 && report.completed);
}

/// A reindex over wings whose lexicons are all current builds none: every
/// wing is reported current and none is owed.
#[test]
fn rebuild_skips_wings_whose_lexicon_is_current() {
    let mut env = env();
    let mut ids = Vec::new();
    for wing in 0..4 { ids.extend(file(&mut env, &format!("wing-{wing}"), "notes", &texts(&format!("w{wing}"), 4))); }
    let first = env.coordinator.rebuild_derived_signals(&env.handle, Some(&ids), None,
        &["lexicon".into()], false, None, NOW).unwrap();
    assert!(first.lexicon_wings.len() == 4 && first.current_lexicon_wings.is_empty());

    let again = env.coordinator.rebuild_derived_signals(&env.handle, Some(&ids), None,
        &["lexicon".into()], false, None, NOW).unwrap();
    assert!(again.lexicon_wings.is_empty(), "no lexicon is rebuilt");
    let mut current = again.current_lexicon_wings.clone(); current.sort();
    let mut built = first.lexicon_wings.clone(); built.sort();
    assert_eq!(current, built);
    assert!(again.completed && again.owed_signals.is_empty(), "current wings are not owed");
}

/// A wing whose membership changed since its lexicon was built is rebuilt;
/// the wings beside it stay current.
#[test]
fn rebuild_builds_only_the_wing_whose_membership_changed() {
    let mut env = env();
    let mut ids = Vec::new();
    for wing in 0..3 { ids.extend(file(&mut env, &format!("wing-{wing}"), "notes", &texts(&format!("w{wing}"), 4))); }
    env.coordinator.rebuild_derived_signals(&env.handle, Some(&ids), None, &["lexicon".into()], false, None, NOW).unwrap();

    ids.extend(file(&mut env, "wing-1", "notes", &["w1 note extra about the harbour ferry".to_string()]));
    let changed = wing_id(&env, "wing-1");
    let report = env.coordinator.rebuild_derived_signals(&env.handle, Some(&ids), None,
        &["lexicon".into()], false, None, NOW).unwrap();
    assert_eq!(report.lexicon_wings, vec![changed.clone()]);
    assert!(report.current_lexicon_wings.len() == 2 && !report.current_lexicon_wings.contains(&changed));
    assert!(report.completed);
}
