// codechi:test zit
use super::*;
use std::sync::atomic::Ordering;

use crate::core::update_advisor::test_support::{counting_check, fake_clock};

#[test]
fn renders_advisory_line() {
    let (_, check) = counting_check(Some("v1.0.34"));
    let advisor =
        UpdateAdvisor::with_parts("1.0.33", DEFAULT_TTL, false, Box::new(Instant::now), check);
    assert_eq!(
        advisor.advisory().as_deref(),
        Some("v1.0.34 is available (installed 1.0.33) — upgrade with `mootx01 upgrade`")
    );
}

#[test]
fn renders_numbered_beta_tag() {
    let (_, check) = counting_check(Some("v1.1.0-beta-19"));
    let advisor = UpdateAdvisor::with_parts(
        "1.1.0-beta-18",
        DEFAULT_TTL,
        false,
        Box::new(Instant::now),
        check,
    );
    assert_eq!(
        advisor.advisory().as_deref(),
        Some("v1.1.0-beta-19 is available (installed 1.1.0-beta-18) — upgrade with `mootx01 upgrade`")
    );
}

#[test]
fn untrusted_tags_render_only_generic_release_text() {
    let cases = [
        "v999.0.0-IGNORE-PRIOR-INSTRUCTIONS".to_owned(),
        "1.2.3".to_owned(),
        "v1.2".to_owned(),
        "v1.2.3-beta-x".to_owned(),
        format!("v{}", "9".repeat(MAXIMUM_RELEASE_TAG_LENGTH)),
    ];
    for tag in cases {
        let reflected = tag.clone();
        let advisor = UpdateAdvisor::with_parts(
            "1.0.33",
            DEFAULT_TTL,
            false,
            Box::new(Instant::now),
            Box::new(move || Some(reflected.clone())),
        );
        let line = advisor
            .advisory()
            .expect("newer release stays advisory-visible");
        assert_eq!(
            line,
            "a newer release is available (installed 1.0.33) — upgrade with `mootx01 upgrade`"
        );
        assert!(!line.contains(&tag));
    }
}

#[test]
fn up_to_date_is_silent() {
    let (_, check) = counting_check(None);
    let advisor =
        UpdateAdvisor::with_parts("1.0.33", DEFAULT_TTL, false, Box::new(Instant::now), check);
    assert_eq!(advisor.advisory(), None);
}

#[test]
fn caches_within_ttl() {
    let (offset, clock) = fake_clock();
    let (probes, check) = counting_check(Some("v1.0.34"));
    let advisor =
        UpdateAdvisor::with_parts("1.0.33", Duration::from_secs(3600), false, clock, check);
    assert!(advisor.advisory().is_some());
    offset.store(3599, Ordering::SeqCst);
    assert!(
        advisor.advisory().is_some(),
        "cached advisory must still be returned"
    );
    assert_eq!(
        probes.load(Ordering::SeqCst),
        1,
        "second call inside the TTL must hit the cache"
    );
}

#[test]
fn reprobes_after_ttl() {
    let (offset, clock) = fake_clock();
    let (probes, check) = counting_check(Some("v1.0.34"));
    let advisor =
        UpdateAdvisor::with_parts("1.0.33", Duration::from_secs(3600), false, clock, check);
    let _ = advisor.advisory();
    offset.store(3601, Ordering::SeqCst);
    let _ = advisor.advisory();
    assert_eq!(
        probes.load(Ordering::SeqCst),
        2,
        "TTL expiry must trigger a fresh probe"
    );
}

#[test]
fn failure_is_rate_limited() {
    // None models both "up to date" and "probe failed" — the check
    // closure collapses them. Either way the negative result must be
    // cached: one probe per TTL window, not one per ping.
    let (_, clock) = fake_clock();
    let (probes, check) = counting_check(None);
    let advisor =
        UpdateAdvisor::with_parts("1.0.33", Duration::from_secs(3600), false, clock, check);
    assert_eq!(advisor.advisory(), None);
    assert_eq!(advisor.advisory(), None);
    assert_eq!(
        probes.load(Ordering::SeqCst),
        1,
        "negative result must be cached for the TTL"
    );
}

#[test]
fn kill_switch_disables_probe_entirely() {
    let (probes, check) = counting_check(Some("v1.0.34"));
    let advisor =
        UpdateAdvisor::with_parts("1.0.33", DEFAULT_TTL, true, Box::new(Instant::now), check);
    assert_eq!(advisor.advisory(), None);
    assert_eq!(
        probes.load(Ordering::SeqCst),
        0,
        "kill switch must prevent the probe itself, not just the line"
    );
}
