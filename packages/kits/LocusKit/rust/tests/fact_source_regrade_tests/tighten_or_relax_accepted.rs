// codechi:test zit
//! A tightening contests accepted facts; a relaxation leaves them accepted; what
//! counts as tightening.
//!
//! Accepted facts (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts)
//!
//! The demotion passes the table check (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts)

use std::collections::HashSet;

use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity, Trust};
use locus_kit::frames::MutationKind;

use super::support::{
    ACCEPTED, ACCESS, CONTESTED_RAW, MUTATE_NOW, REGRADED, WITHDRAWN, add_accepted, bits, demotion_events,
    events, fixture, regrade_events, row,
};

#[test]
fn a_tightening_contests_accepted_facts_and_applies_the_sources_access_with_one_event_of_each() {
    for axis in ["sensitivity", "trust", "exportability"] {
        let f = fixture();
        // An accepted fact needs a canonical source (S-1).
        f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap();
        if axis == "exportability" {
            f.estate.mutate_at(&f.source.id, MutationKind::CorrectExportability(AdjectiveExportability::Public), None, MUTATE_NOW).unwrap();
        }
        let prior = add_accepted(&f, ACCEPTED);
        let other = "00000000-0000-4000-8000-00000000f00e";
        add_accepted(&f, other);
        let kind = match axis {
            "sensitivity" => MutationKind::CorrectSensitivity(AdjectiveSensitivity::Restricted),
            "trust" => MutationKind::CorrectTrust(Trust::Derived),
            _ => MutationKind::CorrectExportability(AdjectiveExportability::Private),
        };
        f.estate.mutate_at(&f.source.id, kind, None, MUTATE_NOW).unwrap();
        let source = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
        assert_ne!(source & ACCESS, prior & ACCESS, "{axis}: the source's tightening committed");
        let mut stamps = Vec::new();
        for id in [ACCEPTED, other] {
            let fact = bits(&row(&f.storage, "kg_facts", id), "adjectiveBitmap");
            assert_eq!(fact & 63, CONTESTED_RAW, "{axis} {id}: contested");
            assert_eq!(fact & ACCESS, source & ACCESS, "{axis} {id}: the source's access");
            assert_eq!(fact & !(ACCESS | 63), prior & !(ACCESS | 63));
            let demotion = demotion_events(&f, id);
            let regrade = regrade_events(&f, id);
            assert!(demotion.len() == 1 && regrade.len() == 1, "{axis} {id}: one event of each");
            let contested = (prior & !63) | CONTESTED_RAW;
            assert_eq!(demotion[0].before_bitmaps.map(|b| b.0), Some(prior));
            assert_eq!(demotion[0].after_bitmaps.0, contested, "the demotion moves only the state");
            assert!(demotion[0].reason.as_deref().unwrap_or("").contains(&f.source.id), "the demotion names the source change");
            assert_eq!(regrade[0].before_bitmaps.map(|b| b.0), Some(contested));
            assert_eq!(regrade[0].after_bitmaps.0, fact);
            stamps.extend(demotion.iter().chain(regrade.iter()).map(|e| (e.hlc.physical_time, e.hlc.logical_count, e.hlc.node_id)));
        }
        let distinct: HashSet<_> = stamps.iter().collect();
        assert_eq!(distinct.len(), stamps.len(), "every event has its own HLC");
        for id in REGRADED {
            assert_eq!(bits(&row(&f.storage, "kg_facts", id), "adjectiveBitmap") & ACCESS, source & ACCESS);
            assert!(demotion_events(&f, id).is_empty());
        }
        assert!(demotion_events(&f, WITHDRAWN).is_empty());
    }
}

#[test]
fn a_relaxing_regrade_leaves_accepted_facts_accepted_including_a_trust_raw_below_canonical() {
    let f = fixture();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Elevated), None, MUTATE_NOW).unwrap();
    add_accepted(&f, ACCEPTED);
    let before = row(&f.storage, "kg_facts", ACCEPTED);
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::Normal), None, MUTATE_NOW).unwrap();
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectExportability(AdjectiveExportability::Public), None, MUTATE_NOW).unwrap();
    // Trust raw 3 -> 1 is more trusted: a relaxation. Copying it onto the
    // accepted fact would break S-1; it is never copied and never refused.
    f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::Observed), None, MUTATE_NOW).unwrap();
    assert_eq!(bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap") >> 18 & 63, Trust::Observed.raw_value());
    assert_eq!(row(&f.storage, "kg_facts", ACCEPTED), before);
    assert!(events(&f, ACCEPTED).is_empty());
}

#[test]
fn tightens_reads_sensitivity_rank_exportability_and_trust_raw() {
    use locus_kit::fact_source_regrade::tightens;
    let base: i64 = (16 << 6) | (32 << 12) | (3 << 18);
    assert!(tightens(base, (base & !(63 << 6)) | (32 << 6)));
    assert!(!tightens(base, base & !(63 << 6)));
    assert!(tightens(base, base & !(63 << 12)));
    assert!(tightens(base, (base & !(63 << 18)) | (4 << 18)));
    assert!(!tightens(base, (base & !(63 << 18)) | (1 << 18)));
    assert!(!tightens(base, base));
    assert!(tightens(base, (base & !(63 << 18)) | (40 << 18)), "an unknown trust raw ranks least trusted");
}

#[test]
fn stricter_reads_trust_as_tightens_does() {
    use locus_kit::fact_source_regrade::{stricter, tightens};
    // Trust bits 18-23; raw 40 is unknown and ranks least trusted.
    assert_eq!(stricter(40 << 18, 3 << 18) >> 18 & 63, 40);
    assert_eq!(stricter(3 << 18, 40 << 18) >> 18 & 63, 40);
    assert_eq!(stricter(3 << 18, 1 << 18) >> 18 & 63, 3);
    assert!(!tightens(40 << 18, stricter(40 << 18, 6 << 18)));
}
